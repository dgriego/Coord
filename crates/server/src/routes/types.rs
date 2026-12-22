//! Item types: the extra details each kind of thing asks for. One level of subtypes.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::new_id;
use crate::error::{Fail, Res};
use axum::Json;
use axum::extract::Path;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension};

pub fn routes(api: Api) -> Api {
    api.get("/api/types", Who::Member, list)
        .post("/api/types", Who::Member, add)
        .patch("/api/types/{id}", Who::Member, edit)
        .delete("/api/types/{id}", Who::Member, remove)
}

fn all(c: &Connection) -> Res<Vec<ItemType>> {
    let row = |r: &rusqlite::Row| {
        let fields: String = r.get(3)?;
        Ok(ItemType { id: r.get(0)?, parent_id: r.get(1)?, name: r.get(2)?, fields: serde_json::from_str(&fields).unwrap_or_default(), used: r.get(4)? })
    };
    Ok(c.prepare_cached(
        "SELECT t.id, t.parent_id, t.name, t.fields, COALESCE(n.used, 0) FROM item_types t
         LEFT JOIN (SELECT type_id, COUNT(*) AS used FROM items GROUP BY type_id) n ON n.type_id = t.id ORDER BY t.name COLLATE NOCASE",
    )?.query_map([], row)?.collect::<Result<_, _>>()?)
}

async fn list(actor: Actor) -> Res<Json<Vec<ItemType>>> {
    Ok(Json(actor.db.read(all).await?))
}

/// Checked name, parent and fields. A repeated field is kept once.
fn checked(b: &ItemTypeIn) -> Res<(String, Option<Id>, String)> {
    let mut fields: Vec<String> = vec![];
    for f in b.fields.iter().filter(|f| !f.trim().is_empty()) {
        let f = check::text("fields", f, 100)?;
        if !fields.iter().any(|have| have.eq_ignore_ascii_case(&f)) {
            fields.push(f);
        }
    }
    if fields.len() > 30 {
        return Err(Fail::field("fields", "Keep it to 30 details."));
    }
    let fields = serde_json::to_string(&fields).map_err(|e| Fail::internal("fields", e))?;
    Ok((check::name("name", &b.name)?, b.parent_id.as_deref().and_then(check::id), fields))
}

/// A parent is a top-level type, and not this one.
fn parent_fits(c: &Connection, parent: Option<&Id>, child: &str) -> Res<()> {
    let Some(parent) = parent else { return Ok(()) };
    let no = |why| Fail::field("parent_id", why);
    let grandparent: Option<Id> = c.prepare_cached("SELECT parent_id FROM item_types WHERE id = ?")?.query_row([parent], |r| r.get(0)).optional()?.ok_or_else(|| no("Pick a type from the list."))?;
    let has_children: bool = c.prepare_cached("SELECT EXISTS (SELECT 1 FROM item_types WHERE parent_id = ?)")?.query_row([child], |r| r.get(0))?;
    if grandparent.is_some() || has_children || parent == child {
        return Err(no("Types go one level deep."));
    }
    Ok(())
}

async fn add(actor: Actor, Body(b): Body<ItemTypeIn>) -> Res<Json<Vec<ItemType>>> {
    let (name, parent, fields) = checked(&b)?;
    let out = actor.db.write(move |c| {
        parent_fits(c, parent.as_ref(), "")?;
        c.execute("INSERT INTO item_types (id, parent_id, name, fields) VALUES (?, ?, ?, ?)", (new_id(), parent, name, fields))?;
        all(c)
    }).await?;
    Ok(Json(out))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<ItemTypeIn>) -> Res<Json<Vec<ItemType>>> {
    let (name, parent, fields) = checked(&b)?;
    let out = actor.db.write(move |c| {
        parent_fits(c, parent.as_ref(), &id)?;
        let n = c.execute("UPDATE item_types SET parent_id = ?, name = ?, fields = ? WHERE id = ?", (parent, name, fields, id))?;
        if n == 0 { Err(Fail::not_found()) } else { all(c) }
    }).await?;
    Ok(Json(out))
}

/// Items of this type stay, with everything written on them.
async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<Json<Vec<ItemType>>> {
    let out = actor.db.write(move |c| {
        c.execute("DELETE FROM item_types WHERE id = ?", [id])?;
        all(c)
    }).await?;
    Ok(Json(out))
}
