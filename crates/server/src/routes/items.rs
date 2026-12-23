//! Items: the things in the rooms. Their parts are in `components.rs`.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{new_id, now};
use crate::error::{Fail, Res};
use crate::model::{By, View, clear_to_order, log, one_item};
use crate::routes::{components, rooms::reorder};
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction, named_params};

const NO_PHOTO: &str = "#d9d3c7";

pub fn routes(api: Api) -> Api {
    api.post("/api/projects/{id}/items", Who::Member, add)
        .get("/api/items/{id}", Who::Member, read)
        .patch("/api/items/{id}", Who::Member, edit)
        .delete("/api/items/{id}", Who::Member, remove)
        .post("/api/items/{id}/copy", Who::Member, copy)
        .post("/api/items/{id}/clear", Who::Costs, clear)
        .put("/api/items/{id}/memo/{component}", Who::Member, memo)
}

async fn read(actor: Actor, Path(id): Path<Id>) -> Res<Json<Item>> {
    Ok(Json(actor.db.read(move |c| one_item(c, &id, View::of(actor.sees_costs))).await?))
}

/// The plain fields of an item, checked. `Some(None)` clears.
#[derive(Default)]
struct Fields {
    schedule: Option<ScheduleKind>, name: Option<String>, type_id: Option<Option<Id>>, qty: Option<u32>, color: Option<String>, image: Option<Option<Id>>, source_url: Option<String>, notes: Option<String>,
    specs: Option<String>, pricing: Option<(Option<i64>, Option<i64>)>, freight: Option<i64>,
}

impl Fields {
    /// People who can't see costs can't set how an item is priced.
    fn check(p: &ItemPatch, sees_costs: bool) -> Res<Self> {
        let pricing = match p.pricing.as_ref().filter(|_| sees_costs) {
            Some(Pricing::Markup { markup }) => Some((Some(check::ppm("markup", *markup)?), None)),
            Some(Pricing::Fixed { price }) => Some((None, Some(check::cents("price", *price)?))),
            None => None,
        };
        Ok(Self {
            schedule: p.schedule,
            name: p.name.as_deref().map(|s| check::name("name", s)).transpose()?, type_id: p.type_id.as_deref().map(check::id), qty: p.qty.map(|n| check::count("qty", n)).transpose()?,
            color: p.color.as_deref().map(|s| check::color("color", s)).transpose()?, image: p.image.as_deref().map(check::id),
            source_url: p.source_url.as_deref().map(|s| web_address("source_url", s)).transpose()?, notes: p.notes.as_deref().map(|s| check::text("notes", s, 5000)).transpose()?,
            specs: p.specs.as_ref().map(specs).transpose()?, pricing, freight: p.freight.map(|v| check::cents("freight", v)).transpose()?,
        })
    }

    fn save(self, c: &Transaction, id: &Id) -> Res<()> {
        self.refuse_agreed(c, id)?;
        if let Some(Some(kind)) = &self.type_id {
            c.prepare_cached("SELECT 1 FROM item_types WHERE id = ?")?.query_row([kind], |_| Ok(())).optional()?.ok_or_else(|| Fail::field("type_id", "Pick a type from the list."))?;
        }
        photo(c, "image", self.image.as_ref().and_then(Option::as_ref))?;
        let (markup, fixed) = self.pricing.unwrap_or_default();
        c.prepare_cached(
            "UPDATE items SET schedule = COALESCE(:schedule, schedule), name = COALESCE(:name, name), type_id = CASE WHEN :type_set THEN :type ELSE type_id END, qty = COALESCE(:qty, qty), color = COALESCE(:color, color),
             image = CASE WHEN :image_set THEN :image ELSE image END, source_url = COALESCE(:url, source_url), notes = COALESCE(:notes, notes), specs = COALESCE(:specs, specs),
             markup = CASE WHEN :pricing_set THEN :markup ELSE markup END, fixed_price = CASE WHEN :pricing_set THEN :fixed ELSE fixed_price END,
             freight = COALESCE(:freight, freight) WHERE id = :id",
        )?.execute(named_params! {
            ":schedule": self.schedule.map(ScheduleKind::as_str), ":name": self.name, ":type_set": self.type_id.is_some(), ":type": self.type_id.flatten(), ":qty": self.qty, ":color": self.color, ":image_set": self.image.is_some(),
            ":image": self.image.flatten(), ":url": self.source_url, ":notes": self.notes, ":specs": self.specs, ":pricing_set": self.pricing.is_some(), ":markup": markup, ":fixed": fixed,
            ":freight": self.freight, ":id": id,
        })?;
        Ok(())
    }

    /// The client signed for this many at this price. Costs can still move, and so does what the studio makes.
    fn refuse_agreed(&self, c: &Transaction, id: &Id) -> Res<()> {
        if self.pricing.is_none() && self.freight.is_none() && self.qty.is_none() {
            return Ok(());
        }
        let (agreed, qty, freight, pricing): (bool, u32, i64, (Option<i64>, Option<i64>)) = c.prepare_cached("SELECT agreed_price IS NOT NULL, qty, freight, markup, fixed_price FROM items WHERE id = ?")?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, (r.get(3)?, r.get(4)?))))?;
        let same = self.qty.is_none_or(|v| v == qty) && self.freight.is_none_or(|v| v == freight) && self.pricing.is_none_or(|v| v == pricing);
        if agreed && !same {
            return Err(Fail::conflict("The client signed for this quantity, price and freight. To change them, open the proposal and choose Make changes."));
        }
        Ok(())
    }
}

/// Only web addresses, so a saved link can't run anything when it's clicked.
pub fn web_address(field: &'static str, s: &str) -> Res<String> {
    let s = check::text(field, s, 2000)?;
    if s.is_empty() {
        return Ok(s);
    }
    let full = if s.contains("://") { s } else { format!("https://{s}") };
    match url::Url::parse(&full) {
        Ok(u) if matches!(u.scheme(), "http" | "https") => Ok(full),
        _ => Err(Fail::field(field, "That doesn't look like a web address.")),
    }
}

fn specs(m: &serde_json::Map<String, serde_json::Value>) -> Res<String> {
    let bad = || Fail::field("specs", "One of these details is too long or isn't text.");
    let ok = m.len() <= 60 && m.iter().all(|(k, v)| k.chars().count() <= 100 && v.as_str().is_some_and(|s| s.chars().count() <= 1000));
    if ok { serde_json::to_string(m).map_err(|_| bad()) } else { Err(bad()) }
}

/// A picture the client may see. Vendor paperwork never qualifies, because it shows what the studio pays.
pub fn photo(c: &Connection, field: &'static str, id: Option<&Id>) -> Res<()> {
    let Some(id) = id else { return Ok(()) };
    let ok = c.prepare_cached("SELECT 1 FROM files WHERE id = ? AND mime LIKE 'image/%' AND NOT private")?.query_row([id], |_| Ok(())).optional()?.is_some();
    if ok { Ok(()) } else { Err(Fail::field(field, "Pick a photo.")) }
}

/// The room's project and name.
fn room(c: &Connection, id: &Id) -> Res<(Id, String)> {
    c.prepare_cached("SELECT project_id, name FROM rooms WHERE id = ?")?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or_else(|| Fail::field("room_id", "Pick a room."))
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<ItemIn>) -> Res<Json<Item>> {
    let name = check::name("name", &b.name)?;
    let parts = components::check_all(b.components, actor.sees_costs)?;
    let patch = ItemPatch {
        room_id: None, name: None, schedule: None, type_id: b.type_id, qty: b.qty, color: b.color, image: b.image, source_url: b.source_url, notes: b.notes, specs: b.specs,
        pricing: b.pricing, freight: b.freight, freight_actual: None, freight_decision: None, position: None, components: None,
    };
    let fields = Fields::check(&patch, actor.sees_costs)?;
    let out = actor.db.write(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&project], |_| Ok(()))?;
        let (home, room_name) = room(c, &b.room_id)?;
        if home != project {
            return Err(Fail::field("room_id", "Pick a room in this project."));
        }
        let id = new_id();
        c.prepare_cached(
            "INSERT INTO items (id, project_id, room_id, name, color, created, markup, position)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, markup, (SELECT COALESCE(MAX(position) + 1, 0) FROM items WHERE room_id = ?3) FROM studio",
        )?.execute((&id, &project, &b.room_id, &name, NO_PHOTO, now().0))?;
        fields.save(c, &id)?;
        components::replace(c, &id, parts)?;
        log(c, Some(&project), By::Person(&actor.id, &actor.name), &format!("added {name} to {room_name}"), Some(format!("item:{id}")), false)?;
        one_item(c, &id, View::of(actor.sees_costs))
    }).await?;
    Ok(Json(out))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(mut b): Body<ItemPatch>) -> Res<Json<Item>> {
    let parts = b.components.take().map(|p| components::check_all(p, actor.sees_costs)).transpose()?;
    let fields = Fields::check(&b, actor.sees_costs)?;
    let actual = b.freight_actual.map(|v| check::cents("freight_actual", v)).transpose()?;
    let out = actor.db.write(move |c| {
        let project: Id = c.prepare_cached("SELECT project_id FROM items WHERE id = ?")?.query_row([&id], |r| r.get(0))?;
        fields.save(c, &id)?;
        freight(c, &id, actual, b.freight_decision)?;
        if let Some(to) = &b.room_id {
            move_to(c, &id, &project, to)?;
        }
        if let Some(position) = b.position {
            let order = c.prepare_cached("SELECT id FROM items WHERE room_id = (SELECT room_id FROM items WHERE id = ?) ORDER BY position, created")?.query_map([&id], |r| r.get(0))?.collect::<Result<_, _>>()?;
            reorder(c, order, &id, position, "UPDATE items SET position = j.key FROM json_each(?) j WHERE items.id = j.value")?;
        }
        if let Some(parts) = parts {
            components::replace(c, &id, parts)?;
        }
        one_item(c, &id, View::of(actor.sees_costs))
    }).await?;
    Ok(Json(out))
}

/// The actual freight, and whether the client is billed the difference. A new actual needs a new decision.
fn freight(c: &Transaction, id: &Id, actual: Option<i64>, decision: Option<FreightDecision>) -> Res<()> {
    if actual.is_none() && decision.is_none() {
        return Ok(());
    }
    let (was, old, invoiced) = c.prepare_cached("SELECT freight_actual, freight_decision, freight_invoice IS NOT NULL FROM items WHERE id = ?")?
        .query_row([id], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, bool>(2)?)))?;
    let now = actual.or(was);
    let kept = old.filter(|_| now == was);
    let decision = decision.map(|d| d.as_str().to_owned()).or_else(|| kept.clone());
    if (now, &decision) == (was, &kept) {
        return Ok(());
    }
    if invoiced {
        return Err(Fail::conflict("This freight difference is already on an invoice, so it can't change. If the invoice is still a draft, delete it first."));
    }
    c.prepare_cached("UPDATE items SET freight_actual = ?, freight_decision = ? WHERE id = ?")?.execute((now, decision, id))?;
    Ok(())
}

/// To the end of another room in the same project.
fn move_to(c: &Transaction, id: &Id, project: &Id, to: &Id) -> Res<()> {
    if room(c, to)?.0 != *project {
        return Err(Fail::field("room_id", "Pick a room in this project."));
    }
    c.prepare_cached("UPDATE items SET room_id = ?1, position = (SELECT COALESCE(MAX(position) + 1, 0) FROM items WHERE room_id = ?1) WHERE id = ?2 AND room_id <> ?1")?.execute((to, id))?;
    Ok(())
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        let (project, name): (Id, String) = c.prepare_cached("SELECT project_id, name FROM items WHERE id = ?")?.query_row([&id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        if let Some(code) = components::sent_order(c, &id)? {
            return Err(Fail::conflict(format!("This is on {code}, which was already sent. Cancel that order first.")));
        }
        super::trash::keep(c, Some(&id), &[])?;
        components::clear_out(c, &id)?;
        // A draft follows its items. Anything already sent to the client keeps its line.
        c.prepare_cached("DELETE FROM proposal_lines WHERE item_id = ? AND proposal_id IN (SELECT id FROM proposals WHERE project_id = ? AND status = 'draft')")?.execute((&id, &project))?;
        c.prepare_cached("DELETE FROM items WHERE id = ?")?.execute([&id])?;
        log(c, Some(&project), By::Person(&actor.id, &actor.name), &format!("removed {name}"), None, false)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct CopyIn { room_id: Id }

/// The same thing again, in this room or any other. It starts over: the client hasn't seen this one.
async fn copy(actor: Actor, Path(id): Path<Id>, Body(b): Body<CopyIn>) -> Res<Json<Item>> {
    let out = actor.db.write(move |c| {
        let name: String = c.prepare_cached("SELECT name FROM items WHERE id = ?")?.query_row([&id], |r| r.get(0))?;
        let (project, room_name) = room(c, &b.room_id)?;
        let new = new_id();
        c.prepare_cached(
            "INSERT INTO items (id, project_id, room_id, type_id, name, qty, color, image, source_url, notes, specs, markup, fixed_price, freight, created, position)
             SELECT ?1, ?2, ?3, type_id, name, qty, color, image, source_url, notes, specs, markup, fixed_price, freight, ?4,
               (SELECT COALESCE(MAX(position) + 1, 0) FROM items WHERE room_id = ?3) FROM items WHERE id = ?5",
        )?.execute((&new, &project, &b.room_id, now().0, &id))?;
        components::copy(c, &id, &new)?;
        log(c, Some(&project), By::Person(&actor.id, &actor.name), &format!("copied {name} to {room_name}"), Some(format!("item:{new}")), false)?;
        one_item(c, &new, View::of(actor.sees_costs))
    }).await?;
    Ok(Json(out))
}

async fn clear(actor: Actor, Path(id): Path<Id>) -> Res<Json<Item>> {
    let out = actor.db.write(move |c| {
        let (project, name, status, cleared): (Id, String, String, bool) = c.prepare_cached("SELECT p.id, i.name, p.status, i.cleared IS NOT NULL FROM items i JOIN projects p ON p.id = i.project_id WHERE i.id = ?")?
            .query_row([&id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        if status != ProjectStatus::Active.as_str() {
            return Err(Fail::conflict("Nothing can be ordered until the project is active: contract signed, first payment in."));
        }
        clear_to_order(c, std::slice::from_ref(&id))?;
        if !cleared {
            log(c, Some(&project), By::Person(&actor.id, &actor.name), &format!("cleared {name} to order"), Some(format!("item:{id}")), false)?;
        }
        one_item(c, &id, View::WithCosts)
    }).await?;
    Ok(Json(out))
}

#[derive(serde::Deserialize)]
struct MemoIn { file_id: Id }

async fn memo(actor: Actor, Path((id, component)): Path<(Id, Id)>, Body(b): Body<MemoIn>) -> Res<Json<Item>> {
    let file = check::id(&b.file_id);
    let out = actor.db.write(move |c| {
        photo(c, "file_id", file.as_ref())?;
        let n = c.prepare_cached("UPDATE components SET memo_file = ? WHERE id = ? AND item_id = ?")?.execute((file, component, &id))?;
        if n == 0 {
            return Err(Fail::not_found());
        }
        one_item(c, &id, View::of(actor.sees_costs))
    }).await?;
    Ok(Json(out))
}
