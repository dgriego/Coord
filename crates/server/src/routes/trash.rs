//! Undo for a deleted item or component. The server keeps the row, so nobody has to send back costs
//! they can't see.
use crate::access::{Actor, Api, Who};
use crate::db::{list, now};
use crate::error::{Fail, Res};
use crate::model::{View, one_item};
use axum::Json;
use axum::extract::Path;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction};

pub fn routes(api: Api) -> Api {
    api.post("/api/trash/{id}/restore", Who::Member, restore)
}

/// Call just before deleting an item and its components, or some components of an item that stays.
pub fn keep(c: &Transaction, item: Option<&Id>, components: &[Id]) -> Res<()> {
    let old = now().0 - 3600;
    c.execute("DELETE FROM trash_items WHERE id IN (SELECT id FROM trash WHERE removed < ?)", [old])?;
    c.execute("DELETE FROM trash_components WHERE id IN (SELECT id FROM trash WHERE removed < ?1) OR item_id IN (SELECT id FROM trash WHERE removed < ?1)", [old])?;
    c.execute("DELETE FROM trash WHERE removed < ?", [old])?;
    let whole: Vec<Id> = item.into_iter().cloned().collect();
    let ids = if whole.is_empty() { components } else { &whole };
    c.execute("INSERT OR REPLACE INTO trash (id, removed) SELECT value, ? FROM rarray(?)", (now().0, list(ids)))?;
    c.execute("INSERT INTO trash_items SELECT * FROM items WHERE id IN rarray(?)", [list(&whole)])?;
    c.execute("INSERT INTO trash_components SELECT * FROM components WHERE id IN rarray(?) OR item_id IN rarray(?)", (list(components), list(&whole)))?;
    Ok(())
}

async fn restore(actor: Actor, Path(id): Path<Id>) -> Res<Json<Item>> {
    let out = actor.db.write(move |c| {
        let item = back(c, &id)?;
        one_item(c, &item, View::of(actor.sees_costs))
    }).await?;
    Ok(Json(out))
}

/// Puts it back and returns its item. A draft order it was on may be gone, so it's ready to order again instead.
fn back(c: &Transaction, id: &Id) -> Res<Id> {
    let late = || Fail::conflict("It's too late to bring this back.");
    let item = belongs_to(c, id)?.ok_or_else(late)?;
    // Its room, or the item a component was on, may have gone since.
    c.execute("INSERT INTO items SELECT * FROM trash_items WHERE id = ? AND room_id IN (SELECT id FROM rooms)", [id])?;
    if !c.query_row("SELECT EXISTS (SELECT 1 FROM items WHERE id = ?)", [&item], |r| r.get(0))? {
        return Err(late());
    }
    c.execute("UPDATE trash_components SET po_id = NULL WHERE id = ?1 OR item_id = ?1", [id])?;
    c.execute("INSERT INTO components SELECT * FROM trash_components WHERE id = ?1 OR item_id = ?1", [id])?;
    c.execute("DELETE FROM trash_items WHERE id = ?", [id])?;
    c.execute("DELETE FROM trash_components WHERE id = ?1 OR item_id = ?1", [id])?;
    c.execute("DELETE FROM trash WHERE id = ?", [id])?;
    Ok(item)
}

fn belongs_to(c: &Connection, id: &Id) -> Res<Option<Id>> {
    Ok(c.query_row(
        "SELECT COALESCE((SELECT id FROM trash_items WHERE id = ?1), (SELECT item_id FROM trash_components WHERE id = ?1)) FROM trash WHERE id = ?1",
        [id], |r| r.get(0),
    ).optional()?.flatten())
}
