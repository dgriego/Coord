//! Things to do, for a project or for the studio itself.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{new_id, now};
use crate::error::{Fail, Res};
use crate::model::{By, log, word};
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, Row, ToSql, named_params};

pub fn routes(api: Api) -> Api {
    api.get("/api/tasks", Who::Member, list)
        .post("/api/tasks", Who::Member, add)
        .patch("/api/tasks/{id}", Who::Member, edit)
        .delete("/api/tasks/{id}", Who::Member, remove)
}

/// Every task is read with this, so the linked item or PO always comes with its name.
const TASK: &str = "SELECT t.*, i.name AS item_name, CASE p.status WHEN 'draft' THEN 'Draft order' ELSE p.code END AS po_code FROM tasks t LEFT JOIN items i ON i.id = t.item_id LEFT JOIN pos p ON p.id = t.po_id";

fn task(r: &Row) -> rusqlite::Result<Task> {
    let (item, po): (Option<Id>, Option<Id>) = (r.get("item_id")?, r.get("po_id")?);
    let link_kind = if item.is_some() { Some(LinkKind::Item) } else { po.as_ref().map(|_| LinkKind::Po) };
    let link_label = if item.is_some() { r.get("item_name")? } else { r.get("po_code")? };
    Ok(Task {
        id: r.get("id")?, project_id: r.get("project_id")?, name: r.get("name")?, due: r.get("due")?, priority: word(r, "priority")?, assignee: r.get("assignee")?,
        link_kind, link_id: item.or(po), link_label, done: r.get::<_, Option<i64>>("done")?.map(At),
    })
}

/// Tasks for a `WHERE …` that comes from code, never from a request.
fn tasks(c: &Connection, rest: &str, params: &[&dyn ToSql]) -> Res<Vec<Task>> {
    Ok(c.prepare_cached(&format!("{TASK} {rest}"))?.query_map(params, task)?.collect::<Result<_, _>>()?)
}

/// What's left to do on a project, soonest first.
pub fn open_for(c: &Connection, project: &Id) -> Res<Vec<Task>> {
    tasks(c, "WHERE t.project_id = ? AND t.done IS NULL ORDER BY t.due IS NULL, t.due, t.created", &[project])
}

fn one(c: &Connection, id: &Id) -> Res<Task> {
    tasks(c, "WHERE t.id = ?", &[id])?.pop().ok_or_else(Fail::not_found)
}

async fn list(actor: Actor) -> Res<Json<Vec<Task>>> {
    let out = actor.db.read(|c| {
        let mut all = tasks(c, "WHERE t.project_id IS NULL AND t.done IS NULL ORDER BY t.due IS NULL, t.due, t.created", &[])?;
        all.extend(tasks(c, "WHERE t.project_id IS NULL AND t.done IS NOT NULL ORDER BY t.done DESC LIMIT 20", &[])?);
        Ok(all)
    }).await?;
    Ok(Json(out))
}

/// The item and PO columns for a link. A project's task can only point at that project's things.
fn link(c: &Connection, b: &TaskIn) -> Res<(Option<Id>, Option<Id>)> {
    let (kind, id) = match (b.link_kind, b.link_id.as_deref().and_then(check::id)) {
        (Some(kind), Some(id)) => (kind, id),
        (None, None) => return Ok((None, None)),
        _ => return Err(Fail::field("link_id", "Pick what this task is about.")),
    };
    let sql = match kind {
        LinkKind::Item => "SELECT project_id FROM items WHERE id = ?",
        LinkKind::Po => "SELECT project_id FROM pos WHERE id = ?",
    };
    let project: Id = c.prepare_cached(sql)?.query_row([&id], |r| r.get(0))?;
    if b.project_id.as_deref().and_then(check::id).as_ref() != Some(&project) {
        return Err(Fail::field("link_id", "Pick something from the same project."));
    }
    Ok(match kind {
        LinkKind::Item => (Some(id), None),
        LinkKind::Po => (None, Some(id)),
    })
}

async fn add(actor: Actor, Body(b): Body<TaskIn>) -> Res<Json<Task>> {
    let name = check::name("name", &b.name)?;
    let due = check::day("due", b.due.as_deref().unwrap_or_default())?;
    let (project, assignee) = (b.project_id.as_deref().and_then(check::id), b.assignee.as_deref().and_then(check::id));
    let out = actor.db.write(move |c| {
        if let Some(p) = &project {
            c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([p], |_| Ok(()))?;
        }
        super::projects::known_people(c, "assignee", assignee.as_slice())?;
        let (item, po) = link(c, &b)?;
        let id = new_id();
        c.prepare_cached("INSERT INTO tasks (id, project_id, name, due, priority, assignee, item_id, po_id, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")?
            .execute((&id, project, name, due, b.priority.unwrap_or(Priority::Normal).as_str(), assignee, item, po, now().0))?;
        one(c, &id)
    }).await?;
    Ok(Json(out))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<TaskPatch>) -> Res<Json<Task>> {
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let due = b.due.map(|s| check::day("due", &s)).transpose()?;
    let assignee = b.assignee.map(|s| check::id(&s));
    let out = actor.db.write(move |c| {
        let before = one(c, &id)?;
        super::projects::known_people(c, "assignee", assignee.as_ref().and_then(Option::as_ref).map_or(&[], std::slice::from_ref))?;
        // Finishing something twice keeps the first time.
        let done = match b.done {
            Some(true) => before.done.or_else(|| Some(now())),
            Some(false) => None,
            None => before.done,
        };
        let finished = done.is_some() && before.done.is_none();
        c.prepare_cached(
            "UPDATE tasks SET name = COALESCE(:name, name), due = CASE WHEN :due_set THEN :due ELSE due END, priority = COALESCE(:priority, priority),
             assignee = CASE WHEN :assignee_set THEN :assignee ELSE assignee END, done = :done,
             done_by = CASE WHEN :done IS NULL THEN NULL WHEN :finished THEN :actor ELSE done_by END WHERE id = :id",
        )?.execute(named_params! {
            ":name": name, ":due_set": due.is_some(), ":due": due.flatten(), ":priority": b.priority.map(Priority::as_str), ":assignee_set": assignee.is_some(),
            ":assignee": assignee.flatten(), ":done": done.map(|d| d.0), ":finished": finished, ":actor": actor.id, ":id": id,
        })?;
        let t = one(c, &id)?;
        if finished && t.project_id.is_some() {
            let target = t.link_kind.zip(t.link_id.as_ref()).map(|(k, id)| format!("{}:{id}", k.as_str()));
            log(c, t.project_id.as_ref(), By::Person(&actor.id, &actor.name), &format!("finished “{}”", t.name), target, false)?;
        }
        Ok(t)
    }).await?;
    Ok(Json(out))
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| Ok(c.prepare_cached("DELETE FROM tasks WHERE id = ?")?.execute([id])?)).await?;
    Ok(StatusCode::NO_CONTENT)
}
