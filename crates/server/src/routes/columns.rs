//! The board's columns. Seven come built in; a studio adds its own beside them.
use crate::access::{Actor, Body};
use crate::check;
use crate::db::new_id;
use crate::error::{Fail, Res};
use crate::model::{column_for, word};
use axum::Json;
use axum::extract::Path;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction};
use std::collections::HashMap;

const MOST: usize = 30;

/// In order, without counts.
pub fn all(c: &Connection) -> Res<Vec<BoardColumn>> {
    let mut q = c.prepare_cached("SELECT * FROM board_columns ORDER BY position")?;
    let rows = q.query_map([], |r| Ok(BoardColumn { id: r.get("id")?, name: r.get("name")?, color: r.get("color")?, stage: word(r, "stage")?, builtin: r.get("builtin")?, count: 0 }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn counted(c: &Connection) -> Res<Vec<BoardColumn>> {
    let mut q = c.prepare_cached(
        "SELECT k.column_id, COUNT(*) FROM components k JOIN items i ON i.id = k.item_id JOIN projects j ON j.id = i.project_id
         WHERE k.column_id IS NOT NULL AND j.status <> 'archived' GROUP BY k.column_id",
    )?;
    let counts = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<HashMap<Id, u32>, _>>()?;
    Ok(all(c)?.into_iter().map(|k| BoardColumn { count: counts.get(&k.id).copied().unwrap_or(0), ..k }).collect())
}

pub async fn add(actor: Actor, Body(b): Body<ColumnIn>) -> Res<Json<Vec<BoardColumn>>> {
    let (name, color) = (check::name("name", &b.name)?, check::color("color", &b.color)?);
    let out = actor.db.write(move |c| {
        let before = all(c)?;
        if before.len() >= MOST {
            return Err(Fail::conflict(format!("A board can have up to {MOST} columns.")));
        }
        let after = b.after.as_deref().and_then(check::id);
        // Without a place, it goes last among the columns at its stage.
        let at = before.iter().rposition(|k| after.as_ref().map_or(k.stage == b.stage, |id| k.id == *id)).ok_or_else(|| Fail::field("after", "That column isn't here any more."))?;
        let id = new_id();
        c.execute("INSERT INTO board_columns (id, name, color, stage, position) VALUES (?, ?, ?, ?, -1)", (&id, name, color, b.stage.as_str()))?;
        let mut order: Vec<Id> = before.into_iter().map(|k| k.id).collect();
        order.insert(at + 1, id);
        renumber(c, &order)?;
        counted(c)
    }).await?;
    Ok(Json(out))
}

fn renumber(c: &Transaction, order: &[Id]) -> Res<()> {
    let mut save = c.prepare_cached("UPDATE board_columns SET position = ? WHERE id = ?")?;
    for (i, id) in order.iter().enumerate() {
        save.execute((i * 10, id))?;
    }
    Ok(())
}

/// `position` is its place in the list, from 0.
pub async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<ColumnPatch>) -> Res<Json<Vec<BoardColumn>>> {
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let color = b.color.map(|s| check::color("color", &s)).transpose()?;
    let out = actor.db.write(move |c| {
        let mut order: Vec<Id> = all(c)?.into_iter().map(|k| k.id).collect();
        let from = order.iter().position(|k| *k == id).ok_or_else(Fail::not_found)?;
        c.execute("UPDATE board_columns SET name = COALESCE(?, name), color = COALESCE(?, color) WHERE id = ?", (name, color, &id))?;
        if let Some(to) = b.position {
            let id = order.remove(from);
            order.insert(usize::try_from(to).unwrap_or(usize::MAX).min(order.len()), id);
            renumber(c, &order)?;
        }
        counted(c)
    }).await?;
    Ok(Json(out))
}

/// Its lines go to the built-in column at the same stage, so nothing changes about the orders themselves.
pub async fn delete(actor: Actor, Path(id): Path<Id>) -> Res<Json<Vec<BoardColumn>>> {
    let out = actor.db.write(move |c| {
        let (builtin, stage) = c.query_row("SELECT builtin, stage FROM board_columns WHERE id = ?", [&id], |r| Ok((r.get::<_, bool>("builtin")?, word(r, "stage")?))).optional()?.ok_or_else(Fail::not_found)?;
        if builtin {
            return Err(Fail::conflict("Every board has this column. You can rename or recolor it."));
        }
        c.execute("UPDATE components SET column_id = ? WHERE column_id = ?", (column_for(c, stage)?, &id))?;
        c.execute("DELETE FROM board_columns WHERE id = ?", [id])?;
        counted(c)
    }).await?;
    Ok(Json(out))
}
