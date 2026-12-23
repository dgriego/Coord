//! PDFs: for the studio, and for whoever holds a link. `coord_paper` sets the pages; this gathers what's on them.
use crate::access::{Actor, Api, Guest, Who};
use crate::app::Ctx;
use crate::db::{Db, now, today};
use crate::error::{Fail, Res};
use crate::model::word;
use crate::routes::revisions::{json, revision};
use crate::routes::signed::moments;
use crate::routes::{files, invoices, proposals, schedules, signed};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header::CACHE_CONTROL};
use axum::response::Response;
use coord_core::money::times;
use coord_core::types::*;
use coord_paper::{Head, Pictures, Stuck, To};
use rusqlite::{Connection, OptionalExtension};

/// The widest a picture is on paper is 40 points. This keeps it sharp when printed.
const PICTURE: u32 = 220;

pub fn routes(api: Api) -> Api {
    api.get("/api/pos/{id}/pdf", Who::Costs, po)
        .get("/api/proposals/{id}/pdf", Who::Member, proposal)
        .get("/api/invoices/{id}/pdf", Who::Costs, invoice)
        .get("/api/schedules/{id}/pdf", Who::Member, schedule)
        .get("/api/public/{link}/pdf/{id}", Who::AnyLink, public)
}

/// A document with everything on it, ready to print. Nothing in it is read again.
struct Sheet { name: String, pictures: Vec<Id>, print: Box<dyn FnOnce(Pictures) -> Result<Vec<u8>, Stuck> + Send> }

async fn po(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Response> {
    print(&ctx, &actor.db, &actor.studio_id, move |c| order_sheet(c, &id)).await
}
async fn proposal(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Response> {
    print(&ctx, &actor.db, &actor.studio_id, move |c| proposal_sheet(c, proposals::load(c, &id)?)).await
}
async fn invoice(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Response> {
    print(&ctx, &actor.db, &actor.studio_id, move |c| invoice_sheet(c, invoices::load(c, &id)?)).await
}
#[derive(serde::Deserialize)]
struct Which { rev: Option<u32> }
async fn schedule(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Query(q): Query<Which>) -> Res<Response> {
    print(&ctx, &actor.db, &actor.studio_id, move |c| schedule_sheet(c, &id, q.rev)).await
}

/// Only documents that belong to the link, and only once they were sent. A vendor's one order is `po`
/// and a client's signed agreement is `contract`, since neither page needs to know their ids.
async fn public(State(ctx): State<Ctx>, guest: Guest, Path((_, id)): Path<(Id, Id)>) -> Res<Response> {
    let (audience, target) = (guest.audience, guest.target_id.clone());
    if audience == LinkAudience::Client && id == "contract" {
        return contract(&ctx, &guest).await;
    }
    print(&ctx, &guest.db, &guest.studio_id, move |c| match audience {
        LinkAudience::Vendor => {
            c.prepare_cached("SELECT 1 FROM pos WHERE id = ? AND status <> 'draft' AND ? = 'po'")?.query_row((&target, &id), |_| Ok(()))?;
            order_sheet(c, &target)
        }
        LinkAudience::Trade => {
            c.prepare_cached("SELECT 1 FROM schedules s JOIN revisions v ON v.schedule_id = s.id WHERE s.id = ? AND s.project_id = ? LIMIT 1")?.query_row((&id, &target), |_| Ok(()))?;
            schedule_sheet(c, &id, None)
        }
        LinkAudience::Client => {
            if let Some(p) = proposals::load_rated(c, std::slice::from_ref(&id))?.pop().map(|(p, _)| p) {
                let theirs = p.project_id == target && !matches!(p.status, ProposalStatus::Draft | ProposalStatus::Replaced);
                return if theirs { proposal_sheet(c, p) } else { Err(Fail::not_found()) };
            }
            let inv = invoices::load(c, &id)?;
            if inv.project_id == target && inv.status != InvoiceStatus::Draft { invoice_sheet(c, inv) } else { Err(Fail::not_found()) }
        }
    }).await
}

async fn contract(ctx: &Ctx, guest: &Guest) -> Res<Response> {
    let file = signed::file(ctx, &guest.db, &guest.studio_id, &guest.target_id).await?.ok_or_else(Fail::not_found)?;
    let bytes = crate::work::read_file(ctx.file_path(&guest.studio_id, &file)).await.map_err(|e| Fail::internal("file read", e.kind()))?;
    Ok(files::respond("Signed contract.pdf", "application/pdf", bytes))
}

async fn print(ctx: &Ctx, db: &Db, studio: &Id, gather: impl FnOnce(&Connection) -> Res<Sheet> + Send + 'static) -> Res<Response> {
    let sheet = db.read(gather).await?;
    let paths: Vec<_> = sheet.pictures.iter().map(|id| (id.clone(), ctx.file_path(studio, id))).collect();
    let print = sheet.print;
    let _turn = ctx.printing.acquire().await;
    let pdf = crate::work::off(move || {
        let pictures = paths.into_iter().filter_map(|(id, path)| Some((id, small(&std::fs::read(path).ok()?)?))).collect();
        print(pictures)
    }).await.map_err(|_| Fail::internal("pdf", "panicked"))?.map_err(|e| Fail::internal("pdf", e))?;
    let mut res = files::respond(&sheet.name, "application/pdf", pdf);
    // Unlike an uploaded file, this one can say something new tomorrow.
    res.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(res)
}

/// A picture that can't be read is left out, and the item's color stands in for it.
fn small(bytes: &[u8]) -> Option<Vec<u8>> {
    let picture = crate::photo::open(bytes)?.thumbnail(PICTURE, PICTURE).to_rgb8();
    let mut out = std::io::Cursor::new(vec![]);
    picture.write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
    Some(out.into_inner())
}

struct Studio { head: Head, upfront_name: String, pay: String }
fn studio(c: &Connection) -> Res<Studio> {
    Ok(c.prepare_cached("SELECT name, address, upfront_name, pay_instructions FROM studio")?
        .query_row([], |r| Ok(Studio { head: Head { studio: r.get(0)?, address: r.get(1)? }, upfront_name: r.get(2)?, pay: r.get(3)? }))?)
}
fn to(c: &Connection, project: &Id) -> Res<To> {
    Ok(c.prepare_cached("SELECT client_name, name FROM projects WHERE id = ?")?.query_row([project], |r| Ok(To { client: r.get(0)?, project: r.get(1)? }))?)
}
/// The day it was sent, or today for a draft.
fn dated(c: &Connection, at: Option<At>) -> Res<Day> {
    at.map_or_else(|| today(c), |at| Ok(moments(c, at)?.0))
}

fn order_sheet(c: &Connection, id: &Id) -> Res<Sheet> {
    let mut q = c.prepare_cached("SELECT * FROM components WHERE po_id = ? ORDER BY item_id, position")?;
    let lines = q.query_map([id], |r| {
        let (qty, unit_cost) = (Milli(r.get("qty")?), Cents(r.get("unit_cost")?));
        let cfa = if r.get("com")? { CfaStatus::Waiting } else { word(r, "cfa")? };
        Ok(VendorPoLine { id: r.get("id")?, name: r.get("name")?, qty, unit: r.get("unit")?, unit_cost, amount: times(unit_cost, qty), cfa, cfa_note: String::new(), cutting_file: None, damaged: false })
    })?.collect::<Result<Vec<_>, _>>()?;
    let Studio { head, .. } = studio(c)?;
    let (po, vendor, sent) = c.prepare_cached("SELECT p.*, v.name AS vendor FROM pos p JOIN vendors v ON v.id = p.vendor_id WHERE p.id = ?")?.query_row([id], |r| {
        let status = word(r, "status")?;
        let code = if status == PoStatus::Draft { "Draft".into() } else { r.get("code")? };
        let po = VendorPo {
            studio: head.studio.clone(), code, status, ship_to: r.get("ship_to")?, notes: r.get("notes")?, total: lines.iter().map(|l| l.amount).sum(), lines,
            vendor_ref: r.get("vendor_ref")?, eta: r.get("eta")?, shipments: vec![],
        };
        Ok((po, r.get::<_, String>("vendor")?, r.get::<_, Option<i64>>("sent")?.map(At)))
    })?;
    let day = dated(c, sent)?;
    Ok(Sheet { name: format!("{}.pdf", po.code), pictures: vec![], print: Box::new(move |_| coord_paper::purchase_order(&head, &vendor, &day, &po)) })
}

/// Everything offered until it's signed, then what was approved. The totals cover the same lines.
fn proposal_sheet(c: &Connection, p: Proposal) -> Res<Sheet> {
    let (Studio { head, .. }, to) = (studio(c)?, to(c, &p.project_id)?);
    let signed_day = p.signed.map(|at| dated(c, Some(at))).transpose()?.unwrap_or_default();
    let (day, name) = (dated(c, p.sent)?, format!("{}, proposal {}.pdf", to.project, p.version));
    let lines: Vec<_> = p.lines.into_iter().filter(|l| p.signed.is_none() || l.decision == Decision::Approved).map(|l| PortalProposalLine {
        id: l.id, room: l.room, name: l.name, detail: l.detail, qty: l.qty, color: l.color, image: l.image, price: l.price, freight: l.freight, decision: l.decision, comment: String::new(),
    }).collect();
    let pictures = lines.iter().filter_map(|l| l.image.clone()).collect();
    let p = PortalProposal { id: p.id, version: p.version, status: p.status, note: p.note, lines, subtotal: p.subtotal, freight: p.freight, tax: p.tax, total: p.total, received: p.received, signed: p.signed, signed_by: p.signed_by, stamp: String::new() };
    Ok(Sheet { name, pictures, print: Box::new(move |pictures| coord_paper::proposal(&head, &to, &day, &signed_day, &p, pictures)) })
}

fn invoice_sheet(c: &Connection, inv: Invoice) -> Res<Sheet> {
    let (Studio { head, upfront_name, pay }, to, day) = (studio(c)?, to(c, &inv.project_id)?, dated(c, inv.sent)?);
    Ok(Sheet { name: format!("Invoice {}.pdf", inv.number), pictures: vec![], print: Box::new(move |_| coord_paper::invoice(&head, &to, &day, &upfront_name, &pay, &inv)) })
}

/// An issued revision, the newest unless one is named. Before the first, the rows as they are now.
fn schedule_sheet(c: &Connection, id: &Id, number: Option<u32>) -> Res<Sheet> {
    let (project, name, kind): (Id, String, ScheduleKind) = c.prepare_cached("SELECT project_id, name, kind FROM schedules WHERE id = ?")?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?, word(r, "kind")?)))?;
    let issued = c.prepare_cached("SELECT * FROM revisions WHERE schedule_id = ?1 AND (?2 IS NULL OR number = ?2) ORDER BY number DESC LIMIT 1")?
        .query_row((id, number), |r| Ok((revision(r)?, json(r, "rows")?))).optional()?;
    let (revision, rows) = match issued {
        Some(found) => found,
        None if number.is_some() => return Err(Fail::not_found()),
        None => (Revision { number: 0, issued: now(), by: Id::new(), note: String::new(), changes: vec![] }, schedules::load(c, id)?.rows),
    };
    let (Studio { head, .. }, To { project, .. }, day) = (studio(c)?, to(c, &project)?, dated(c, Some(revision.issued))?);
    let pictures = rows.iter().filter_map(|r: &ScheduleRow| r.image.clone()).collect();
    let file = if revision.number == 0 { format!("{name}, draft.pdf") } else { format!("{name}, revision {}.pdf", revision.number) };
    let s = TradeSchedule { id: id.clone(), name, kind, columns: kind.columns(), revision, rows };
    Ok(Sheet { name: file, pictures, print: Box::new(move |pictures| coord_paper::schedule(&head, &project, &day, &s, pictures)) })
}
