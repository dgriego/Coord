//! What the client is asked to approve and pay for. A draft follows its items; sending freezes it.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::{list, new_id};
use crate::error::{Fail, Res};
use crate::links;
use crate::model::{By, Pick, View, items, word};
use crate::routes::payments;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use coord_core::money::portion;
use coord_core::kinds::names_the_maker;
use coord_core::types::*;
use rusqlite::{Connection, Row, Transaction};
use std::collections::{HashMap, HashSet};

pub use crate::routes::payments::{payments_for, record};
pub use crate::routes::signing::{decide, pay, revise, send, sign};

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/proposals", Who::Member, index)
        .post("/api/projects/{id}/proposals", Who::Member, add)
        .get("/api/proposals/{id}", Who::Member, show)
        .patch("/api/proposals/{id}", Who::Member, edit)
        .delete("/api/proposals/{id}", Who::Member, delete)
        .post("/api/proposals/{id}/send", Who::Member, send_it)
        .post("/api/proposals/{id}/revise", Who::Member, revise_it)
        .post("/api/proposals/{id}/payments", Who::Costs, pay_it)
        .delete("/api/payments/{id}", Who::Costs, payments::delete)
}

async fn index(actor: Actor, Path(project): Path<Id>) -> Res<Json<Vec<Proposal>>> {
    let all = actor.db.read(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&project], |_| Ok(()))?;
        let ids = c.prepare_cached("SELECT id FROM proposals WHERE project_id = ?")?.query_map([&project], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
        Ok(load_rated(c, &ids)?.into_iter().map(|(p, _)| p).collect())
    }).await?;
    Ok(Json(all))
}

async fn show(actor: Actor, Path(id): Path<Id>) -> Res<Json<Proposal>> {
    Ok(Json(actor.db.read(move |c| load(c, &id)).await?))
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<ProposalIn>) -> Res<Json<Proposal>> {
    Ok(Json(actor.db.write(move |c| load(c, &create(c, &project, b)?)).await?))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<ProposalPatch>) -> Res<Json<Proposal>> {
    let note = b.note.map(|n| check::text("note", &n, 2000)).transpose()?;
    let out = actor.db.write(move |c| {
        let project = draft(c, &id)?;
        c.execute("UPDATE proposals SET note = COALESCE(?, note) WHERE id = ?", (note, &id))?;
        if let Some(items) = b.item_ids {
            set_items(c, &project, &id, &items)?;
        }
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

async fn delete(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        draft(c, &id)?;
        Ok(c.execute("DELETE FROM proposals WHERE id = ?", [id])?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Serialize)]
struct Sent { proposal: Proposal, link: ShareLink }

async fn send_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<Sent>> {
    let who = (actor.id, actor.name);
    let proposal = actor.db.write(move |c| {
        send(c, &id, By::Person(&who.0, &who.1))?;
        load(c, &id)
    }).await?;
    let link = links::ensure(&ctx, &actor.studio_id, LinkAudience::Client, &proposal.project_id).await?;
    Ok(Json(Sent { proposal, link }))
}

async fn revise_it(actor: Actor, Path(id): Path<Id>) -> Res<Json<Proposal>> {
    let who = (actor.id, actor.name);
    Ok(Json(actor.db.write(move |c| load(c, &revise(c, &id, By::Person(&who.0, &who.1))?)).await?))
}

async fn pay_it(actor: Actor, Path(id): Path<Id>, Body(b): Body<PaymentIn>) -> Res<Json<Proposal>> {
    let who = (actor.id, actor.name);
    let out = actor.db.write(move |c| {
        pay(c, &id, b, By::Person(&who.0, &who.1))?;
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

/// The project of a proposal that can still change.
fn draft(c: &Transaction, id: &Id) -> Res<Id> {
    let (project, status): (Id, String) = c.query_row("SELECT project_id, status FROM proposals WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if status != ProposalStatus::Draft.as_str() {
        return Err(Fail::conflict("The client already has this proposal. Make a new one to change it."));
    }
    Ok(project)
}

/// A new draft. Versions number themselves.
pub fn create(c: &Transaction, project: &Id, b: ProposalIn) -> Res<Id> {
    let note = check::text("note", b.note.as_deref().unwrap_or_default(), 2000)?;
    c.query_row("SELECT 1 FROM projects WHERE id = ?", [project], |_| Ok(()))?;
    let id = new_id();
    c.execute(
        "INSERT INTO proposals (id, project_id, version, note) SELECT ?1, ?2, COALESCE(MAX(version), 0) + 1, ?3 FROM proposals WHERE project_id = ?2",
        (&id, project, note),
    )?;
    set_items(c, project, &id, &b.item_ids)?;
    Ok(id)
}

fn set_items(c: &Transaction, project: &Id, proposal: &Id, ids: &[Id]) -> Res<()> {
    let mut seen = HashSet::new();
    let ids: Vec<Id> = ids.iter().filter(|id| seen.insert(*id)).cloned().collect();
    let found: usize = c.query_row("SELECT COUNT(*) FROM items WHERE project_id = ? AND id IN rarray(?)", (project, list(&ids)), |r| r.get(0))?;
    if found != ids.len() {
        return Err(Fail::field("item_ids", "One of those items isn't in this project any more."));
    }
    c.execute("DELETE FROM proposal_lines WHERE proposal_id = ?", [proposal])?;
    let mut insert = c.prepare_cached("INSERT INTO proposal_lines (id, proposal_id, item_id, position) VALUES (?, ?, ?, ?)")?;
    for (i, item) in ids.iter().enumerate() {
        insert.execute((new_id(), proposal, item, i))?;
    }
    Ok(())
}

pub fn load(c: &Connection, id: &Id) -> Res<Proposal> {
    load_rated(c, std::slice::from_ref(id))?.pop().map(|(p, _)| p).ok_or_else(Fail::not_found)
}

/// Proposals with the tax rate each one uses, newest version first. The same few queries however many there are.
pub fn load_rated(c: &Connection, ids: &[Id]) -> Res<Vec<(Proposal, Ppm)>> {
    let mut lines = lines(c, ids)?;
    let mut paid = payments::payments_by(c, ids)?;
    let mut q = c.prepare_cached(
        "SELECT p.*, CASE p.status WHEN 'draft' THEN j.tax ELSE p.tax END AS rate
         FROM proposals p JOIN projects j ON j.id = p.project_id WHERE p.id IN rarray(?) ORDER BY p.version DESC",
    )?;
    let rows = q.query_map([list(ids)], |r| {
        let id: Id = r.get("id")?;
        let rate = Ppm(r.get("rate")?);
        Ok((proposal(r, lines.remove(&id).unwrap_or_default(), paid.remove(&id).unwrap_or_default(), rate)?, rate))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn proposal(r: &Row, lines: Vec<ProposalLine>, payments: Vec<Payment>, rate: Ppm) -> rusqlite::Result<Proposal> {
    let status: ProposalStatus = word(r, "status")?;
    let signed = matches!(status, ProposalStatus::Signed | ProposalStatus::Paid);
    let Totals { subtotal, freight, tax, total } = totals(lines.iter().filter(|l| !signed || l.decision == Decision::Approved), rate);
    Ok(Proposal {
        id: r.get("id")?, project_id: r.get("project_id")?, version: r.get("version")?, status, note: r.get("note")?,
        lines, subtotal, freight, tax, total,
        sent: r.get::<_, Option<i64>>("sent")?.map(At), opened: r.get::<_, Option<i64>>("opened")?.map(At),
        signed: r.get::<_, Option<i64>>("signed")?.map(At), signed_by: r.get("signed_by")?, paid: r.get::<_, Option<i64>>("paid")?.map(At),
        received: payments.iter().map(|p| p.amount).sum(), payments,
    })
}

pub struct Totals { pub subtotal: Cents, pub freight: Cents, pub tax: Cents, pub total: Cents }

/// Tax is rounded once, on the lines and their freight together.
pub fn totals<'a>(lines: impl Iterator<Item = &'a ProposalLine>, rate: Ppm) -> Totals {
    let (subtotal, freight) = lines.fold((Cents(0), Cents(0)), |(p, f), l| (p + l.price, f + l.freight));
    let tax = portion(subtotal + freight, rate);
    Totals { subtotal, freight, tax, total: subtotal + freight + tax }
}

fn lines(c: &Connection, ids: &[Id]) -> Res<HashMap<Id, Vec<ProposalLine>>> {
    let mut q = c.prepare_cached(
        "SELECT l.*, p.status = 'draft' AS draft FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id
         WHERE l.proposal_id IN rarray(?) ORDER BY l.proposal_id, l.position",
    )?;
    let rows = q.query_map([list(ids)], |r| Ok((r.get::<_, Id>("proposal_id")?, r.get::<_, bool>("draft")?, line(r)?)))?.collect::<Result<Vec<_>, _>>()?;
    let items = rows.iter().filter(|(_, draft, _)| *draft).filter_map(|(_, _, l)| l.item_id.clone()).collect::<Vec<_>>();
    let live = follow(c, &items)?;
    let mut out: HashMap<Id, Vec<ProposalLine>> = HashMap::new();
    for (proposal, draft, line) in rows {
        // A draft drops an item that was deleted. A sent proposal keeps showing what was sent.
        let now = if draft { line.item_id.as_ref().and_then(|i| live.get(i)).map(|l| ProposalLine { id: line.id, ..l.clone() }) } else { Some(line) };
        out.entry(proposal).or_default().extend(now);
    }
    Ok(out)
}

fn line(r: &Row) -> rusqlite::Result<ProposalLine> {
    Ok(ProposalLine {
        id: r.get("id")?, item_id: r.get("item_id")?, room: r.get("room")?, name: r.get("name")?, detail: r.get("detail")?, qty: r.get("qty")?,
        color: r.get("color")?, image: r.get("image")?, price: Cents(r.get("price")?), freight: Cents(r.get("freight")?), decision: word(r, "decision")?, comment: r.get("comment")?,
    })
}

/// Lines as their items stand now, by item.
fn follow(c: &Connection, ids: &[Id]) -> Res<HashMap<Id, ProposalLine>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let mut q = c.prepare_cached("SELECT i.id, r.name FROM items i JOIN rooms r ON r.id = i.room_id WHERE i.id IN rarray(?)")?;
    let rooms = q.query_map([list(ids)], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<HashMap<Id, String>, _>>()?;
    let live = items(c, Pick::Ids(ids), View::NoCosts)?.into_iter().map(|i| {
        let detail = facts(&i).into_iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ");
        let room = rooms.get(&i.id).cloned().unwrap_or_default();
        let line = ProposalLine { id: Id::new(), item_id: Some(i.id.clone()), room, name: i.name, detail, qty: i.qty, color: i.color, image: i.image, price: i.price, freight: i.freight, decision: Decision::Pending, comment: String::new() };
        (i.id, line)
    });
    Ok(live.collect())
}

/// What a client may read about a piece. Its brand and model stay in the studio, so nobody shops it elsewhere.
fn facts(item: &Item) -> Vec<(&str, &str)> {
    details(item).filter(|(k, _)| !names_the_maker(k)).collect()
}

/// The item's filled-in fields that may leave the studio. One that names where it was bought may not, unless it's asked for as the brand.
pub fn details(item: &Item) -> impl Iterator<Item = (&str, &str)> {
    let vendors: Vec<String> = item.components.iter().filter_map(|k| k.vendor_name.as_ref()).map(|n| n.to_lowercase()).collect();
    let safe = move |k: &str, v: &str| !v.is_empty() && (names_the_maker(k) || !vendors.iter().any(|n| v.to_lowercase().contains(n)));
    item.specs.iter().filter_map(|(k, v)| Some((k.as_str(), v.as_str()?))).filter(move |(k, v)| safe(k, v))
}
