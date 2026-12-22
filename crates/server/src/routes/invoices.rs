//! Invoices: drafted from what is unbilled, sent as a link, paid by hand. `billing` decides what goes on one.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::db::{list, new_id, now};
use crate::error::{Fail, Res};
use crate::links;
use crate::model::{By, log, word};
use crate::routes::billing::{Gathered, claim, gather};
use crate::routes::payments::{payments_by, record};
use crate::routes::signing::client_name;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, Transaction};
use std::collections::HashMap;

pub fn routes(api: Api) -> Api {
    let api = api.get("/api/projects/{id}/invoices", Who::Costs, index)
        .post("/api/projects/{id}/invoices", Who::Costs, add)
        .get("/api/invoices/{id}", Who::Costs, show)
        .delete("/api/invoices/{id}", Who::Costs, remove)
        .post("/api/invoices/{id}/send", Who::Costs, send_it)
        .post("/api/invoices/{id}/payments", Who::Costs, pay_it);
    super::milestones::routes(api)
}

async fn index(actor: Actor, Path(project): Path<Id>) -> Res<Json<Vec<Invoice>>> {
    Ok(Json(actor.db.read(move |c| for_project(c, &project)).await?))
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<InvoiceIn>) -> Res<Json<Invoice>> {
    Ok(Json(actor.db.write(move |c| load(c, &draft(c, &project, b.is_final)?)).await?))
}

async fn show(actor: Actor, Path(id): Path<Id>) -> Res<Json<Invoice>> {
    Ok(Json(actor.db.read(move |c| load(c, &id)).await?))
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| discard(c, &id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Serialize)]
struct Sent { invoice: Invoice, link: ShareLink }

async fn send_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<Sent>> {
    let who = (actor.id, actor.name);
    let invoice = actor.db.write(move |c| {
        send(c, &id, By::Person(&who.0, &who.1))?;
        load(c, &id)
    }).await?;
    let link = links::ensure(&ctx, &actor.studio_id, LinkAudience::Client, &invoice.project_id).await?;
    Ok(Json(Sent { invoice, link }))
}

async fn pay_it(actor: Actor, Path(id): Path<Id>, Body(b): Body<PaymentIn>) -> Res<Json<Invoice>> {
    let who = (actor.id, actor.name);
    let out = actor.db.write(move |c| {
        pay(c, &id, b, By::Person(&who.0, &who.1))?;
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

fn target(id: &Id) -> Option<String> {
    Some(format!("invoice:{id}"))
}

/// Newest first.
pub fn for_project(c: &Connection, project: &Id) -> Res<Vec<Invoice>> {
    c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([project], |_| Ok(()))?;
    let ids = c.prepare_cached("SELECT id FROM invoices WHERE project_id = ?")?.query_map([project], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
    load_all(c, &ids)
}

pub fn load(c: &Connection, id: &Id) -> Res<Invoice> {
    load_all(c, std::slice::from_ref(id))?.pop().ok_or_else(Fail::not_found)
}

/// Three queries, however many invoices.
fn load_all(c: &Connection, ids: &[Id]) -> Res<Vec<Invoice>> {
    let mut lines: HashMap<Id, Vec<InvoiceLine>> = HashMap::new();
    let mut q = c.prepare_cached("SELECT * FROM invoice_lines WHERE invoice_id IN rarray(?) ORDER BY invoice_id, position")?;
    for row in q.query_map([list(ids)], |r| Ok((r.get::<_, Id>("invoice_id")?, InvoiceLine { kind: word(r, "kind")?, text: r.get("text")?, detail: r.get("detail")?, amount: Cents(r.get("amount")?) })))? {
        let (id, line) = row?;
        lines.entry(id).or_default().push(line);
    }
    let mut paid = payments_by(c, ids)?;
    let mut q = c.prepare_cached("SELECT * FROM invoices WHERE id IN rarray(?) ORDER BY number DESC")?;
    let rows = q.query_map([list(ids)], |r| {
        let id: Id = r.get("id")?;
        invoice(r, lines.remove(&id).unwrap_or_default(), paid.remove(&id).unwrap_or_default())
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn invoice(r: &Row, lines: Vec<InvoiceLine>, payments: Vec<Payment>) -> rusqlite::Result<Invoice> {
    Ok(Invoice {
        id: r.get("id")?, project_id: r.get("project_id")?, number: r.get("number")?, status: word(r, "status")?,
        total: lines.iter().map(|l| l.amount).sum(), lines, refund: Cents(r.get("refund")?), is_final: r.get("is_final")?,
        created: At(r.get("created")?), sent: r.get::<_, Option<i64>>("sent")?.map(At), paid: r.get::<_, Option<i64>>("paid")?.map(At),
        received: payments.iter().map(|p| p.amount).sum(), payments,
    })
}

/// Gathers everything unbilled into a new draft.
pub fn draft(c: &Transaction, project: &Id, is_final: bool) -> Res<Id> {
    let open = c.query_row("SELECT 1 FROM invoices WHERE project_id = ? AND status = 'draft'", [project], |_| Ok(())).optional()?;
    if open.is_some() {
        return Err(Fail::conflict("There's already a draft invoice here. Send it or delete it, then start the next one."));
    }
    let Gathered { lines, upfront_used, refund } = gather(c, project, is_final)?;
    let number: u32 = c.query_row("UPDATE studio SET invoice_seq = invoice_seq + 1 RETURNING invoice_seq", [], |r| r.get(0))?;
    let id = new_id();
    c.execute(
        "INSERT INTO invoices (id, project_id, number, is_final, upfront_used, refund, created) VALUES (?, ?, ?, ?, ?, ?, ?)",
        (&id, project, number, is_final, upfront_used.0, refund.0, now().0),
    )?;
    let mut save = c.prepare_cached("INSERT INTO invoice_lines (invoice_id, position, kind, text, detail, amount) VALUES (?, ?, ?, ?, ?, ?)")?;
    for (i, l) in lines.iter().enumerate() {
        save.execute((&id, i, l.kind.as_str(), &l.text, &l.detail, l.amount.0))?;
    }
    claim(c, project, &id)?;
    Ok(id)
}

fn number_of_draft(c: &Transaction, id: &Id) -> Res<u32> {
    let (number, status): (u32, String) = c.query_row("SELECT number, status FROM invoices WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if status == InvoiceStatus::Draft.as_str() { Ok(number) } else { Err(Fail::conflict("The client already has this invoice.")) }
}

/// What it gathered is unbilled again. Nobody outside saw its number, so the last one is used again.
fn discard(c: &Transaction, id: &Id) -> Res<()> {
    let number = number_of_draft(c, id)?;
    c.execute("DELETE FROM invoices WHERE id = ?", [id])?;
    c.execute("UPDATE studio SET invoice_seq = invoice_seq - 1 WHERE invoice_seq = ?", [number])?;
    Ok(())
}

pub fn send(c: &Transaction, id: &Id, by: By) -> Res<()> {
    let number = number_of_draft(c, id)?;
    c.execute("UPDATE invoices SET status = 'sent', sent = ? WHERE id = ?", (now().0, id))?;
    let inv = load(c, id)?;
    log(c, Some(&inv.project_id), by, &format!("sent invoice {number}"), target(id), false)?;
    settle(c, &inv)?;
    Ok(())
}

pub fn pay(c: &Transaction, id: &Id, b: PaymentIn, by: By) -> Res<()> {
    let inv = load(c, id)?;
    if inv.status == InvoiceStatus::Draft {
        return Err(Fail::conflict("Send this invoice first. Then its payment can be recorded."));
    }
    record(c, &inv.project_id, "invoice", id, inv.total, b)?;
    log(c, Some(&inv.project_id), by, &format!("recorded a payment for invoice {}", inv.number), target(id), false)?;
    if settle(c, &load(c, id)?)? {
        let client = client_name(c, &inv.project_id)?;
        log(c, Some(&inv.project_id), By::Outside(&client), &format!("paid invoice {}", inv.number), target(id), true)?;
    }
    Ok(())
}

/// Paid once what came in reaches the total, which is right away when nothing is due. True when that just happened.
fn settle(c: &Transaction, inv: &Invoice) -> Res<bool> {
    if inv.received < inv.total {
        return Ok(false);
    }
    Ok(c.execute("UPDATE invoices SET status = 'paid', paid = ? WHERE id = ? AND status = 'sent'", (now().0, &inv.id))? == 1)
}
