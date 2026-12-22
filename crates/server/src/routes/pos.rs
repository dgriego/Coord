//! Purchase orders: one vendor, one address, numbered when it's sent.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::list;
use crate::error::{Fail, Res};
use crate::links;
use crate::model::{ActivityOf, By, Pick, View, activity, items, word};
use crate::routes::files;
use crate::routes::flags::{Clock, flag, rank};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use coord_core::money::times;
use coord_core::types::*;
use rusqlite::{Connection, Row, Transaction};
use std::collections::HashMap;

pub use crate::routes::ordering::{ack, cancel, generate, send, ship, unship};

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/pos", Who::Member, index)
        .post("/api/projects/{id}/pos", Who::Costs, make)
        .get("/api/pos/{id}", Who::Member, show)
        .patch("/api/pos/{id}", Who::Costs, edit)
        .delete("/api/pos/{id}", Who::Costs, delete)
        .post("/api/pos/{id}/send", Who::Costs, send_it)
        .post("/api/pos/{id}/ack", Who::Member, ack_it)
        .post("/api/pos/{id}/shipments", Who::Member, ship_it)
        .delete("/api/shipments/{id}", Who::Member, unship_it)
        .post("/api/pos/{id}/cancel", Who::Costs, cancel_it)
}

async fn index(actor: Actor, Path(project): Path<Id>) -> Res<Json<Vec<Po>>> {
    let view = View::of(actor.sees_costs);
    let out = actor.db.read(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&project], |_| Ok(()))?;
        let ids = c.prepare_cached("SELECT id FROM pos WHERE project_id = ?")?.query_map([&project], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
        load_all(c, &ids, view)
    }).await?;
    Ok(Json(out))
}

async fn make(actor: Actor, Path(project): Path<Id>, Body(b): Body<GeneratePosIn>) -> Res<Json<Vec<Po>>> {
    let out = actor.db.write(move |c| load_all(c, &generate(c, &project, &b.component_ids)?, View::WithCosts)).await?;
    Ok(Json(out))
}

async fn show(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<PoDetail>> {
    respond(&ctx, &actor, id).await
}

/// The whole order, with its link for people who may hand it out: it shows what the studio pays.
async fn respond(ctx: &Ctx, actor: &Actor, id: Id) -> Res<Json<PoDetail>> {
    let (view, po) = (View::of(actor.sees_costs), id.clone());
    let mut out = actor.db.read(move |c| load(c, &po, view)).await?;
    if actor.sees_costs {
        out.link = links::find(ctx, &actor.studio_id, LinkAudience::Vendor, &id).await?;
    }
    Ok(Json(out))
}

/// Runs one step on an order, as this person, then shows the order.
async fn step(ctx: &Ctx, actor: &Actor, id: Id, f: impl FnOnce(&Transaction, &Id, By) -> Res<()> + Send + 'static) -> Res<Json<PoDetail>> {
    let (po, who) = (id.clone(), (actor.id.clone(), actor.name.clone()));
    actor.db.write(move |c| f(c, &po, By::Person(&who.0, &who.1))).await?;
    respond(ctx, actor, id).await
}

async fn edit(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Body(b): Body<PoPatch>) -> Res<Json<PoDetail>> {
    let notes = b.notes.map(|s| check::text("notes", &s, 2000)).transpose()?;
    let ship_to = b.ship_to.map(|s| check::text("ship_to", &s, 1000)).transpose()?;
    let vendor_ref = b.vendor_ref.map(|s| check::text("vendor_ref", &s, 200)).transpose()?;
    let eta = b.eta.map(|s| check::day("eta", &s)).transpose()?;
    step(&ctx, &actor, id, move |c, id, _| {
        let status: String = c.query_row("SELECT status FROM pos WHERE id = ?", [id], |r| r.get(0))?;
        if status == PoStatus::Cancelled.as_str() {
            return Err(Fail::conflict("This order was cancelled."));
        }
        if status != PoStatus::Draft.as_str() && (notes.is_some() || ship_to.is_some()) {
            return Err(Fail::conflict("The vendor already has this order, so its address and notes can't change. Cancel it and send a new one."));
        }
        c.execute(
            "UPDATE pos SET notes = COALESCE(?, notes), ship_to = COALESCE(?, ship_to), vendor_ref = COALESCE(?, vendor_ref), eta = CASE WHEN ? THEN ? ELSE eta END WHERE id = ?",
            (notes, ship_to, vendor_ref, eta.is_some(), eta.flatten(), id),
        )?;
        Ok(())
    }).await
}

async fn delete(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        let status: String = c.query_row("SELECT status FROM pos WHERE id = ?", [&id], |r| r.get(0))?;
        if status != PoStatus::Draft.as_str() {
            return Err(Fail::conflict("This order was sent, so it stays on record. Cancel it instead."));
        }
        Ok(c.execute("DELETE FROM pos WHERE id = ?", [id])?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn send_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<PoDetail>> {
    let (po, who) = (id.clone(), (actor.id.clone(), actor.name.clone()));
    actor.db.write(move |c| send(c, &po, By::Person(&who.0, &who.1))).await?;
    links::ensure(&ctx, &actor.studio_id, LinkAudience::Vendor, &id).await?;
    respond(&ctx, &actor, id).await
}

async fn ack_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Body(b): Body<AckIn>) -> Res<Json<PoDetail>> {
    step(&ctx, &actor, id, |c, id, by| ack(c, id, b, by)).await
}

async fn ship_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Body(b): Body<ShipmentIn>) -> Res<Json<PoDetail>> {
    step(&ctx, &actor, id, |c, id, by| ship(c, id, b, by)).await
}

async fn unship_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<PoDetail>> {
    let who = (actor.id.clone(), actor.name.clone());
    let po = actor.db.write(move |c| unship(c, &id, By::Person(&who.0, &who.1))).await?;
    respond(&ctx, &actor, po).await
}

async fn cancel_it(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Json<PoDetail>> {
    step(&ctx, &actor, id, cancel).await
}

/// The share link isn't here: it lives in the control file. Handlers add it.
pub fn load(c: &Connection, id: &Id, view: View) -> Res<PoDetail> {
    let po = load_all(c, std::slice::from_ref(id), view)?.pop().ok_or_else(Fail::not_found)?;
    let mut q = c.prepare_cached("SELECT DISTINCT item_id FROM components WHERE po_id = ?")?;
    let on = q.query_map([id], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
    let found = items(c, Pick::Ids(&on), view)?;
    let item_ids = found.iter().map(|i| i.id.clone()).collect();
    let components = found.into_iter().flat_map(|i| i.components).filter(|k| k.po_id.as_ref() == Some(id)).collect();
    let (notes, ack): (String, Option<Id>) = c.prepare_cached("SELECT notes, ack_file FROM pos WHERE id = ?")?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let ack_file = match ack {
        Some(file) if view == View::WithCosts => files::info(c, &file)?,
        _ => None,
    };
    let activity = activity(c, ActivityOf::Target, &format!("po:{id}"), 50)?;
    Ok(PoDetail { po, notes, components, item_ids, ack_file, shipments: shipments(c, id)?, link: None, activity })
}

/// Two queries, however many orders. Newest first.
pub fn load_all(c: &Connection, ids: &[Id], view: View) -> Res<Vec<Po>> {
    let mut sums = sums(c, ids)?;
    let mut q = c.prepare_cached(
        "SELECT p.*, COALESCE((SELECT MAX(s.eta) FROM shipments s WHERE s.po_id = p.id), p.eta) AS arrives, v.name AS vendor_name
         FROM pos p JOIN vendors v ON v.id = p.vendor_id WHERE p.id IN rarray(?) ORDER BY p.created DESC, p.rowid DESC",
    )?;
    let rows = q.query_map([list(ids)], |r| {
        let sum = sums.remove(&r.get::<_, Id>("id")?).unwrap_or_default();
        po(r, sum, view)
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn po(r: &Row, sum: Sum, view: View) -> rusqlite::Result<Po> {
    let status: PoStatus = word(r, "status")?;
    let code: String = r.get("code")?;
    Ok(Po {
        id: r.get("id")?, code: if status == PoStatus::Draft { "Draft".into() } else { code }, project_id: r.get("project_id")?,
        vendor_id: r.get("vendor_id")?, vendor_name: r.get("vendor_name")?, status,
        sent: r.get::<_, Option<i64>>("sent")?.map(At), acknowledged: r.get::<_, Option<i64>>("acknowledged")?.map(At),
        vendor_ref: r.get("vendor_ref")?, eta: r.get("arrives")?, ship_to: r.get("ship_to")?,
        total: (view == View::WithCosts).then_some(sum.total), lines: sum.lines, flag: sum.flag,
    })
}

#[derive(Default)]
struct Sum { total: Cents, lines: u32, flag: Option<String> }

fn sums(c: &Connection, ids: &[Id]) -> Res<HashMap<Id, Sum>> {
    let (clock, ids) = (Clock::read(c)?, list(ids));
    let mut q = c.prepare_cached(&format!(
        "SELECT k.po_id, k.unit_cost, k.qty, {} AS flag FROM components k JOIN pos p ON p.id = k.po_id JOIN board_columns b ON b.id = k.column_id WHERE k.po_id IN rarray(:ids)",
        flag()
    ))?;
    let mut params = clock.params();
    params.push((":ids", &ids));
    let rows = q.query_map(&*params, |r| Ok((r.get::<_, Id>(0)?, times(Cents(r.get(1)?), Milli(r.get(2)?)), r.get::<_, Option<String>>(3)?)))?;
    let mut out: HashMap<Id, Sum> = HashMap::new();
    for row in rows {
        let (po, amount, flag) = row?;
        let sum = out.entry(po).or_default();
        sum.total += amount;
        sum.lines += 1;
        sum.flag = sum.flag.take().into_iter().chain(flag).min_by_key(|f| rank(f));
    }
    Ok(out)
}

pub fn shipments(c: &Connection, po: &Id) -> Res<Vec<Shipment>> {
    let mut q = c.prepare_cached("SELECT * FROM shipments WHERE po_id = ? ORDER BY rowid")?;
    let rows = q.query_map([po], |r| {
        let (carrier, number): (String, String) = (r.get("carrier")?, r.get("number")?);
        Ok(Shipment { id: r.get("id")?, track_url: track(&carrier, &number), carrier, number, shipped: r.get("shipped")?, eta: r.get("eta")?, note: r.get("note")? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The carrier's own page. Freight companies and white-glove delivery mostly don't have one.
fn track(carrier: &str, number: &str) -> Option<String> {
    let carrier = carrier.to_lowercase();
    let known = [
        ("ups", "https://www.ups.com/track?tracknum="), ("fedex", "https://www.fedex.com/fedextrack/?trknbr="),
        ("usps", "https://tools.usps.com/go/TrackConfirmAction?tLabels="), ("dhl", "https://www.dhl.com/us-en/home/tracking.html?tracking-id="),
    ];
    let words: Vec<&str> = carrier.split(|c: char| !c.is_alphanumeric()).collect();
    let (_, page) = known.iter().find(|(name, _)| words.contains(name))?;
    let number: String = number.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    (!number.is_empty()).then(|| format!("{page}{number}"))
}
