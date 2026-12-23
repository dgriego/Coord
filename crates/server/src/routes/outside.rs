//! Pages for people outside the studio, each holding one link: the client, a vendor, a contractor.
//! Every query starts from what the link points at, never from an id alone.
use crate::access::{Api, Body, Guest, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::now;
use crate::error::{Fail, Res};
use crate::model::{By, log, word};
use crate::routes::receiving::{add_cutting, can_take_cutting};
use crate::routes::revisions::{json, revision};
use crate::routes::{files, onboarding, ordering, portal, pos, signing};
use axum::Json;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::handler::Handler;
use axum::http::StatusCode;
use coord_core::money::times;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction};

/// A photo from a phone or a scanned PDF.
const MAX_FILE: usize = 25 * 1024 * 1024;
/// Far more than one order needs in a day, and too few to fill the disk.
const FILES_A_DAY: u32 = 100;

pub fn routes(api: Api) -> Api {
    let (client, vendor, trade) = (Who::Link(LinkAudience::Client), Who::Link(LinkAudience::Vendor), Who::Link(LinkAudience::Trade));
    api.get("/api/public/{link}/home", client, home)
        .post("/api/public/{link}/contract/sign", client, sign_contract)
        .post("/api/public/{link}/lines/{id}", client, decide)
        .post("/api/public/{link}/proposals/{id}/sign", client, sign_proposal)
        .get("/api/public/{link}/po", vendor, po)
        .post("/api/public/{link}/po/ack", vendor, ack)
        .post("/api/public/{link}/po/shipments", vendor, ship)
        .post("/api/public/{link}/po/file", vendor, ack_file.layer(DefaultBodyLimit::max(MAX_FILE)))
        .post("/api/public/{link}/po/cutting/{component}", vendor, cutting.layer(DefaultBodyLimit::max(MAX_FILE)))
        .get("/api/public/{link}/schedules", trade, schedules)
}

async fn home(guest: Guest) -> Res<Json<PortalHome>> {
    let project = guest.target_id;
    let (new, out) = {
        let project = project.clone();
        guest.db.read(move |c| Ok((portal::unopened(c, &project)?, portal::home(c, &project)?))).await?
    };
    if new {
        guest.db.write(move |c| portal::mark_opened(c, &project)).await?;
    }
    Ok(Json(out))
}

/// Does one thing for the client, then shows their page again.
async fn then_home(guest: Guest, f: impl FnOnce(&Transaction, &Id) -> Res<()> + Send + 'static) -> Res<Json<PortalHome>> {
    let project = guest.target_id;
    let out = guest.db.write(move |c| {
        f(c, &project)?;
        portal::home(c, &project)
    }).await?;
    Ok(Json(out))
}

async fn sign_contract(guest: Guest, Body(b): Body<SignIn>) -> Res<Json<PortalHome>> {
    let name = check::name("name", &b.name)?;
    then_home(guest, move |c, project| {
        portal::sign_contract(c, project, &name, b.seen.as_deref())?;
        log(c, Some(project), By::Outside(&signing::client_name(c, project)?), "signed the contract", None, true)?;
        onboarding::after_signing(c, project)
    }).await
}

async fn decide(guest: Guest, Path((_, line)): Path<(Id, Id)>, Body(b): Body<LineDecisionIn>) -> Res<Json<PortalHome>> {
    then_home(guest, move |c, project| signing::decide(c, project, &line, b)).await
}

async fn sign_proposal(guest: Guest, Path((_, id)): Path<(Id, Id)>, Body(b): Body<SignIn>) -> Res<Json<PortalHome>> {
    then_home(guest, move |c, project| signing::sign(c, project, &id, &b)).await
}

async fn po(guest: Guest) -> Res<Json<VendorPo>> {
    Ok(Json(guest.db.read(move |c| vendor_po(c, &guest.target_id)).await?))
}

/// The vendor's own order and nothing about the client.
fn vendor_po(c: &Connection, id: &Id) -> Res<VendorPo> {
    let mut q = c.prepare_cached("SELECT * FROM components WHERE po_id = ? ORDER BY item_id, position")?;
    let lines = q.query_map([id], |r| {
        let (qty, unit_cost) = (Milli(r.get("qty")?), Cents(r.get("unit_cost")?));
        Ok(VendorPoLine { id: r.get("id")?, name: r.get("name")?, qty, unit: r.get("unit")?, unit_cost, amount: times(unit_cost, qty), cfa: word(r, "cfa")?, cfa_note: r.get("cfa_note")?, cutting_file: r.get("cutting_file")?, damaged: r.get("damaged")? })
    })?.collect::<Result<Vec<_>, _>>()?;
    let shipments = pos::shipments(c, id)?;
    Ok(c.prepare_cached("SELECT p.*, s.name AS studio FROM pos p JOIN studio s WHERE p.id = ? AND p.status <> 'draft'")?.query_row([id], |r| {
        Ok(VendorPo {
            studio: r.get("studio")?, code: r.get("code")?, status: word(r, "status")?, ship_to: r.get("ship_to")?, notes: r.get("notes")?,
            total: lines.iter().map(|l| l.amount).sum(), lines, vendor_ref: r.get("vendor_ref")?, eta: r.get("eta")?, shipments,
        })
    })?)
}

/// Does one thing for the vendor, in the vendor's name, then shows their order again.
async fn then_po(guest: Guest, f: impl FnOnce(&Transaction, &Id, By) -> Res<()> + Send + 'static) -> Res<Json<VendorPo>> {
    let id = guest.target_id;
    let out = guest.db.write(move |c| {
        let vendor: String = c.prepare_cached("SELECT v.name FROM pos p JOIN vendors v ON v.id = p.vendor_id WHERE p.id = ?")?.query_row([&id], |r| r.get(0))?;
        f(c, &id, By::Outside(&vendor))?;
        vendor_po(c, &id)
    }).await?;
    Ok(Json(out))
}

async fn ack(guest: Guest, Body(b): Body<AckIn>) -> Res<Json<VendorPo>> {
    // A file goes through its own route. An id here could name someone else's.
    then_po(guest, |c, id, by| ordering::ack(c, id, AckIn { file: None, ..b }, by)).await
}

async fn ship(guest: Guest, Body(b): Body<ShipmentIn>) -> Res<Json<VendorPo>> {
    then_po(guest, |c, id, by| ordering::ship(c, id, b, by)).await
}

#[derive(serde::Deserialize)]
struct Named { #[serde(default)] name: String, #[serde(default)] lot: String }

/// A link has no account behind it, so what it can send is limited.
fn room_for_a_file(c: &Connection, po: &Id) -> Res<()> {
    let sent: u32 = c.prepare_cached(
        "SELECT COUNT(*) FROM activity a JOIN pos p ON p.project_id = a.project_id JOIN vendors v ON v.id = p.vendor_id WHERE p.id = ? AND a.person IS NULL AND a.who = v.name AND a.at > ?",
    )?.query_row((po, now().0 - 86_400), |r| r.get(0))?;
    if sent < FILES_A_DAY { Ok(()) } else { Err(Fail::new(StatusCode::TOO_MANY_REQUESTS, "slow_down", "That's a lot for one day. Try again tomorrow, or send it to the studio directly.")) }
}

async fn ack_file(State(ctx): State<Ctx>, guest: Guest, Query(q): Query<Named>, body: Bytes) -> Res<Json<VendorPo>> {
    let id = guest.target_id.clone();
    guest.db.read(move |c| ordering::live(c, &id).and_then(|_| room_for_a_file(c, &id))).await?;
    let file = files::store(&ctx, &guest.db, &guest.studio_id, &q.name, body, true).await?.id;
    then_po(guest, |c, id, by| ordering::ack(c, id, AckIn { vendor_ref: None, eta: None, file: Some(file) }, by)).await
}

async fn cutting(State(ctx): State<Ctx>, guest: Guest, Path((_, component)): Path<(Id, Id)>, Query(q): Query<Named>, body: Bytes) -> Res<Json<VendorPo>> {
    let (id, part) = (guest.target_id.clone(), component.clone());
    guest.db.read(move |c| {
        c.query_row("SELECT 1 FROM components WHERE id = ? AND po_id = ?", (&part, &id), |_| Ok(())).optional()?.ok_or_else(Fail::not_found)?;
        can_take_cutting(c, &part)?;
        room_for_a_file(c, &id)
    }).await?;
    // It's shown beside the memo sample to people who can't see costs, and a PDF could be a price list.
    if body.starts_with(b"%PDF") {
        return Err(Fail::field("file", "Send a photo of the cutting (JPEG, PNG or WebP)."));
    }
    let file = files::store(&ctx, &guest.db, &guest.studio_id, &q.name, body, false).await?.id;
    then_po(guest, move |c, _, by| add_cutting(c, &component, &file, &q.lot, by).map(|_| ())).await
}

async fn schedules(guest: Guest) -> Res<Json<TradeHome>> {
    Ok(Json(guest.db.read(move |c| trade_home(c, &guest.target_id)).await?))
}

/// The newest issue of each schedule.
fn trade_home(c: &Connection, project: &Id) -> Res<TradeHome> {
    let (studio, project_name) = c.prepare_cached("SELECT s.name, p.name FROM projects p JOIN studio s WHERE p.id = ?")?.query_row([project], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let mut q = c.prepare_cached(
        "SELECT s.id, s.name, s.kind, v.* FROM schedules s JOIN revisions v ON v.schedule_id = s.id AND v.number = (SELECT MAX(number) FROM revisions WHERE schedule_id = s.id)
         WHERE s.project_id = ? ORDER BY s.rowid",
    )?;
    let schedules = q.query_map([project], |r| {
        let kind: ScheduleKind = word(r, "kind")?;
        Ok(TradeSchedule { id: r.get("id")?, name: r.get("name")?, kind, columns: kind.columns(), revision: revision(r)?, rows: json(r, "rows")? })
    })?.collect::<Result<_, _>>()?;
    Ok(TradeHome { studio, project_name, schedules })
}
