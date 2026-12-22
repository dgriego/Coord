//! The people a studio buys from.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::new_id;
use crate::error::{Fail, Res};
use crate::routes::items::web_address;
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

pub fn routes(api: Api) -> Api {
    api.get("/api/vendors", Who::Member, list)
        .post("/api/vendors", Who::Member, add)
        .get("/api/vendors/{id}", Who::Member, read)
        .patch("/api/vendors/{id}", Who::Member, edit)
        .delete("/api/vendors/{id}", Who::Member, remove)
}

/// One query for one vendor or all of them: how much is open, and how quickly they answer.
fn vendors(c: &Connection, only: Option<&Id>) -> Res<Vec<Vendor>> {
    let row = |r: &Row| {
        Ok(Vendor {
            id: r.get("id")?, name: r.get("name")?, email: r.get("email")?, phone: r.get("phone")?, website: r.get("website")?, account: r.get("account")?, notes: r.get("notes")?,
            open_orders: r.get("open_orders")?, ack_days: r.get("ack_days")?,
        })
    };
    Ok(c.prepare_cached(
        "SELECT v.*, COUNT(p.id) FILTER (WHERE p.status IN ('sent', 'acknowledged', 'shipped')) AS open_orders,
           CASE WHEN COUNT(p.acknowledged) >= 2 THEN CAST(ROUND(AVG(p.acknowledged - p.sent) / 86400.0) AS INTEGER) END AS ack_days
         FROM vendors v LEFT JOIN pos p ON p.vendor_id = v.id WHERE :id IS NULL OR v.id = :id GROUP BY v.id ORDER BY v.name",
    )?.query_map(named_params! { ":id": only }, row)?.collect::<Result<_, _>>()?)
}

fn one(c: &Connection, id: &Id) -> Res<Vendor> {
    vendors(c, Some(id))?.pop().ok_or_else(Fail::not_found)
}

async fn list(actor: Actor) -> Res<Json<Vec<Vendor>>> {
    Ok(Json(actor.db.read(|c| vendors(c, None)).await?))
}

async fn read(actor: Actor, Path(id): Path<Id>) -> Res<Json<Vendor>> {
    Ok(Json(actor.db.read(move |c| one(c, &id)).await?))
}

fn name_is_free(c: &Connection, name: Option<&String>, except: &str) -> Res<()> {
    let Some(name) = name else { return Ok(()) };
    let taken = c.prepare_cached("SELECT 1 FROM vendors WHERE name = ? AND id <> ?")?.query_row((name, except), |_| Ok(())).optional()?.is_some();
    if taken { Err(Fail::field("name", "You already have a vendor with that name.")) } else { Ok(()) }
}

/// Email, phone, website, account and notes, checked.
type Details = [Option<String>; 5];

fn details(b: VendorPatch) -> Res<Details> {
    let text = |field, v: Option<String>, max| v.map(|s| check::text(field, &s, max)).transpose();
    let website = b.website.map(|s| web_address("website", &s)).transpose()?;
    Ok([text("email", b.email, 254)?, text("phone", b.phone, 50)?, website, text("account", b.account, 100)?, text("notes", b.notes, 5000)?])
}

fn save(c: &Connection, id: &Id, name: Option<String>, [email, phone, website, account, notes]: Details) -> Res<Vendor> {
    c.prepare_cached(
        "UPDATE vendors SET name = COALESCE(?, name), email = COALESCE(?, email), phone = COALESCE(?, phone), website = COALESCE(?, website), account = COALESCE(?, account), notes = COALESCE(?, notes) WHERE id = ?",
    )?.execute((name, email, phone, website, account, notes, id))?;
    one(c, id)
}

async fn add(actor: Actor, Body(b): Body<VendorIn>) -> Res<Json<Vendor>> {
    let name = check::name("name", &b.name)?;
    let details = details(VendorPatch { name: None, email: b.email, phone: b.phone, website: b.website, account: b.account, notes: b.notes })?;
    let out = actor.db.write(move |c| {
        name_is_free(c, Some(&name), "")?;
        let id = new_id();
        c.execute("INSERT INTO vendors (id, name) VALUES (?, ?)", (&id, name))?;
        save(c, &id, None, details)
    }).await?;
    Ok(Json(out))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<VendorPatch>) -> Res<Json<Vendor>> {
    let name = b.name.as_deref().map(|s| check::name("name", s)).transpose()?;
    let details = details(b)?;
    let out = actor.db.write(move |c| {
        name_is_free(c, name.as_ref(), &id)?;
        save(c, &id, name, details)
    }).await?;
    Ok(Json(out))
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        let used: bool = c.query_row("SELECT EXISTS (SELECT 1 FROM components WHERE vendor_id = ?1) OR EXISTS (SELECT 1 FROM pos WHERE vendor_id = ?1)", [&id], |r| r.get(0))?;
        if used {
            return Err(Fail::conflict("Some items or orders use this vendor. Choose another vendor for them first."));
        }
        Ok(c.execute("DELETE FROM vendors WHERE id = ?", [&id])?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}
