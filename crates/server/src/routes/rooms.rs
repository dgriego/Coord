//! Rooms and the notes on a project.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{new_id, now};
use crate::error::{Fail, Res};
use crate::model::{By, Pick, View, advance, items, log};
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, Transaction};

pub fn routes(api: Api) -> Api {
    api.post("/api/projects/{id}/rooms", Who::Member, add)
        .patch("/api/rooms/{id}", Who::Member, edit)
        .delete("/api/rooms/{id}", Who::Member, remove)
        .post("/api/rooms/{id}/installed", Who::Member, installed)
        .post("/api/projects/{id}/notes", Who::Member, add_note)
        .delete("/api/notes/{id}", Who::Member, remove_note)
}

/// Rooms with client prices added up. Each figure includes the next: what's paid is also approved,
/// and what's approved is also planned. Declined items aren't part of the plan.
pub fn with_money(c: &Connection, project: &Id, items: &[Item]) -> Res<Vec<Room>> {
    let row = |r: &rusqlite::Row| Ok(Room { id: r.get(0)?, name: r.get(1)?, budget: Cents(r.get(2)?), money: RoomMoney { planned: Cents(0), approved: Cents(0), paid: Cents(0) } });
    let mut rooms: Vec<Room> = c.prepare_cached("SELECT id, name, budget FROM rooms WHERE project_id = ? ORDER BY position")?.query_map([project], row)?.collect::<Result<_, _>>()?;
    for room in &mut rooms {
        for item in items.iter().filter(|i| i.room_id == room.id) {
            // An item cleared by hand was paid for some other way, whatever the client's last answer.
            let paid = item.client == ClientState::Paid || item.journey >= Journey::Paid;
            if paid || item.client != ClientState::Declined {
                room.money.planned += item.price;
            }
            if paid || item.client == ClientState::Approved {
                room.money.approved += item.price;
            }
            if paid {
                room.money.paid += item.price;
            }
        }
    }
    Ok(rooms)
}

pub fn notes(c: &Connection, project: &Id) -> Res<Vec<Note>> {
    let row = |r: &rusqlite::Row| Ok(Note { id: r.get(0)?, text: r.get(1)?, by: r.get(2)?, at: At(r.get(3)?) });
    Ok(c.prepare_cached("SELECT id, text, by, at FROM notes WHERE project_id = ? ORDER BY at DESC, rowid DESC")?.query_map([project], row)?.collect::<Result<_, _>>()?)
}

/// Puts `id` at `position` among its neighbors.
pub fn reorder(c: &Transaction, mut order: Vec<Id>, id: &Id, position: u32, sql: &str) -> Res<()> {
    order.retain(|o| o != id);
    let at = usize::try_from(position).map_or(order.len(), |p| p.min(order.len()));
    order.insert(at, id.clone());
    let order = serde_json::to_string(&order).map_err(|e| Fail::internal("reorder", e))?;
    c.prepare_cached(sql)?.execute([order])?;
    Ok(())
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<RoomIn>) -> Res<Json<Created>> {
    let (name, budget) = (check::name("name", &b.name)?, b.budget.map(|v| check::cents("budget", v)).transpose()?);
    let id = new_id();
    let row = (id.clone(), name, budget.unwrap_or(0), project);
    actor.db.write(move |c| {
        let n = c.prepare_cached(
            "INSERT INTO rooms (id, name, budget, project_id, position)
             SELECT ?, ?, ?, id, (SELECT COALESCE(MAX(position) + 1, 0) FROM rooms WHERE project_id = projects.id) FROM projects WHERE id = ?",
        )?.execute(row)?;
        if n == 0 { Err(Fail::not_found()) } else { Ok(()) }
    }).await?;
    Ok(Json(Created { id }))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<RoomPatch>) -> Res<StatusCode> {
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let budget = b.budget.map(|v| check::cents("budget", v)).transpose()?;
    actor.db.write(move |c| {
        let project: Id = c.prepare_cached("UPDATE rooms SET name = COALESCE(?, name), budget = COALESCE(?, budget) WHERE id = ? RETURNING project_id")?.query_row((name, budget, &id), |r| r.get(0))?;
        let Some(position) = b.position else { return Ok(()) };
        let order = c.prepare_cached("SELECT id FROM rooms WHERE project_id = ? ORDER BY position")?.query_map([project], |r| r.get(0))?.collect::<Result<_, _>>()?;
        reorder(c, order, &id, position, "UPDATE rooms SET position = j.key FROM json_each(?) j WHERE rooms.id = j.value")
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        let used: bool = c.prepare_cached("SELECT EXISTS (SELECT 1 FROM items WHERE room_id = ?)")?.query_row([&id], |r| r.get(0))?;
        if used {
            return Err(Fail::conflict("This room still has items in it. Move or delete them first."));
        }
        Ok(c.prepare_cached("DELETE FROM rooms WHERE id = ?")?.execute([&id])?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Install day: everything here and in good condition is now in the room.
async fn installed(actor: Actor, Path(id): Path<Id>) -> Res<Json<Vec<Item>>> {
    let out = actor.db.write(move |c| {
        let (project, room): (Id, String) = c.prepare_cached("SELECT project_id, name FROM rooms WHERE id = ?")?.query_row([&id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut parts: Vec<Id> = vec![];
        let mut here: Vec<Id> = vec![];
        let mut q = c.prepare_cached("SELECT k.id, k.item_id, b.stage = 'received' AND NOT k.damaged FROM items i JOIN components k ON k.item_id = i.id LEFT JOIN board_columns b ON b.id = k.column_id WHERE i.room_id = ?")?;
        for row in q.query_map([&id], |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?, r.get::<_, Option<bool>>(2)?)))? {
            let (part, item, ready) = row?;
            if ready == Some(true) {
                parts.push(part);
            }
            here.push(item);
        }
        if parts.is_empty() {
            return Err(Fail::conflict("Nothing in this room has been received in good condition yet."));
        }
        advance(c, &parts, OrderStage::Installed)?;
        here.dedup();
        let items = items(c, Pick::Ids(&here), View::of(actor.sees_costs))?;
        let done = items.iter().all(|i| i.journey == Journey::Installed);
        let text = if done { format!("finished installing {room}") } else { format!("installed what's arrived in {room}") };
        log(c, Some(&project), By::Person(&actor.id, &actor.name), &text, None, done)?;
        Ok(items)
    }).await?;
    Ok(Json(out))
}

async fn add_note(actor: Actor, Path(project): Path<Id>, Body(b): Body<NoteIn>) -> Res<StatusCode> {
    let text = check::text("text", &b.text, 5000)?;
    if text.is_empty() {
        return Err(Fail::field("text", "Write something first."));
    }
    let row = (new_id(), text, actor.id, now().0, project);
    actor.db.write(move |c| {
        let n = c.prepare_cached("INSERT INTO notes (id, text, by, at, project_id) SELECT ?, ?, ?, ?, id FROM projects WHERE id = ?")?.execute(row)?;
        if n == 0 { Err(Fail::not_found()) } else { Ok(()) }
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_note(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| Ok(c.prepare_cached("DELETE FROM notes WHERE id = ?")?.execute([id])?)).await?;
    Ok(StatusCode::NO_CONTENT)
}
