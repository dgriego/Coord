//! Lighting, plumbing, finishes: what the contractor builds from.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{list, new_id};
use crate::error::{Fail, Res};
use crate::model::{By, View, one_item, word};
use crate::routes::items::photo;
use crate::routes::proposals::details;
use crate::routes::revisions::{self, changes, json, to_json};
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::kinds::column_for;
use coord_core::types::*;
use rusqlite::{Connection, Row, Transaction};
use std::collections::{BTreeMap, HashMap};

pub use crate::routes::revisions::issue;

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/schedules", Who::Member, index)
        .post("/api/projects/{id}/schedules", Who::Member, add)
        .get("/api/schedules/{id}", Who::Member, show)
        .patch("/api/schedules/{id}", Who::Member, edit)
        .delete("/api/schedules/{id}", Who::Member, delete)
        .post("/api/schedules/{id}/rows", Who::Member, row_add)
        .patch("/api/schedule-rows/{id}", Who::Member, row_edit)
        .delete("/api/schedule-rows/{id}", Who::Member, row_delete)
        .post("/api/schedules/{id}/issue", Who::Member, issue_it)
}

async fn index(actor: Actor, Path(project): Path<Id>) -> Res<Json<Vec<Schedule>>> {
    let out = actor.db.read(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&project], |_| Ok(()))?;
        let ids = c.prepare_cached("SELECT id FROM schedules WHERE project_id = ?")?.query_map([&project], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
        load_all(c, &ids)
    }).await?;
    Ok(Json(out))
}

async fn show(actor: Actor, Path(id): Path<Id>) -> Res<Json<Schedule>> {
    Ok(Json(actor.db.read(move |c| load(c, &id)).await?))
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<ScheduleIn>) -> Res<Json<Schedule>> {
    Ok(Json(actor.db.write(move |c| load(c, &create(c, &project, &b)?)).await?))
}

pub fn create(c: &Transaction, project: &Id, b: &ScheduleIn) -> Res<Id> {
    let (name, prefix) = (check::name("name", &b.name)?, check::text("prefix", &b.prefix, 10)?);
    c.query_row("SELECT 1 FROM projects WHERE id = ?", [project], |_| Ok(()))?;
    let id = new_id();
    let kind = b.kind.or_else(|| ScheduleKind::of(&name)).unwrap_or(ScheduleKind::Other);
    c.execute("INSERT INTO schedules (id, project_id, name, prefix, kind) VALUES (?, ?, ?, ?, ?)", (&id, project, name, prefix, kind.as_str()))?;
    Ok(id)
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<SchedulePatch>) -> Res<Json<Schedule>> {
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let prefix = b.prefix.map(|s| check::text("prefix", &s, 10)).transpose()?;
    let out = actor.db.write(move |c| {
        c.execute("UPDATE schedules SET name = COALESCE(?, name), prefix = COALESCE(?, prefix) WHERE id = ?", (name, prefix, &id))?;
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

async fn delete(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    let n = actor.db.write(move |c| Ok(c.execute("DELETE FROM schedules WHERE id = ?", [id])?)).await?;
    if n == 0 { Err(Fail::not_found()) } else { Ok(StatusCode::NO_CONTENT) }
}

async fn row_add(actor: Actor, Path(id): Path<Id>, Body(b): Body<ScheduleRowIn>) -> Res<Json<Schedule>> {
    let out = actor.db.write(move |c| {
        add_row(c, &id, b)?;
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

/// Text fields as they were typed, checked. `None` was left out.
struct Typed { tag: Option<String>, name: Option<String>, location: Option<String>, finish: Option<String>, spec: Option<String>, notes: Option<String> }

fn typed(b: ScheduleRowPatch) -> Res<Typed> {
    let text = |f, v: Option<String>, max| v.map(|s| check::text(f, &s, max)).transpose();
    Ok(Typed {
        tag: text("tag", b.tag, 20)?, name: text("name", b.name, 200)?, location: text("location", b.location, 200)?,
        finish: text("finish", b.finish, 200)?, spec: text("spec", b.spec, 1000)?, notes: text("notes", b.notes, 1000)?,
    })
}

/// The kind's own columns, checked. One it doesn't have is a mistake, not something to lose quietly.
fn own_columns(kind: ScheduleKind, given: Option<BTreeMap<String, String>>) -> Res<BTreeMap<String, String>> {
    given.unwrap_or_default().into_iter().map(|(k, v)| {
        if kind.table().any(|c| c.0 == k) { Ok((k, check::text("details", &v, 200)?)) } else { Err(Fail::field("details", "This schedule doesn't have that column.")) }
    }).collect()
}

fn refuse_other_kinds(kind: ScheduleKind, name: &str) -> Res<()> {
    if kind.takes(name) {
        return Ok(());
    }
    let sounds = ScheduleKind::of(name).map_or("something else", ScheduleKind::said);
    Err(Fail::field("name", format!("“{name}” sounds like {sounds}, and this schedule is only for {}.", kind.said())))
}

/// Blank fields fill from the item, once. After that the row is edited on its own.
pub fn add_row(c: &Transaction, schedule: &Id, b: ScheduleRowIn) -> Res<Id> {
    let (project, prefix, kind): (Id, String, ScheduleKind) = c.query_row("SELECT project_id, prefix, kind FROM schedules WHERE id = ?", [schedule], |r| Ok((r.get(0)?, r.get(1)?, word(r, "kind")?)))?;
    let item = b.item_id.as_deref().and_then(check::id);
    let mut known = match &item {
        Some(id) => from_item(c, &project, kind, id)?,
        None => ScheduleRow { id: Id::new(), item_id: None, tag: String::new(), name: String::new(), location: String::new(), qty: 1, finish: String::new(), spec: String::new(), notes: String::new(), details: BTreeMap::new(), image: None },
    };
    let image = b.image.as_deref().and_then(check::id);
    photo(c, "image", image.as_ref())?;
    known.details.extend(own_columns(kind, b.details)?.into_iter().filter(|(_, v)| !v.is_empty()));
    let t = typed(ScheduleRowPatch { tag: b.tag, name: b.name, location: b.location, qty: None, finish: b.finish, spec: b.spec, notes: b.notes, image: None, details: None })?;
    for (field, value) in [(&mut known.tag, t.tag), (&mut known.name, t.name), (&mut known.location, t.location), (&mut known.finish, t.finish), (&mut known.spec, t.spec), (&mut known.notes, t.notes)] {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            *field = value;
        }
    }
    let name = check::name("name", &known.name)?;
    if item.is_none() {
        refuse_other_kinds(kind, &name)?;
    }
    let qty = check::count("qty", b.qty.unwrap_or(known.qty))?;
    if known.tag.is_empty() {
        known.tag = next_tag(c, schedule, &prefix)?;
    }
    let id = new_id();
    c.execute(
        "INSERT INTO schedule_rows (id, schedule_id, item_id, position, tag, name, location, qty, finish, spec, notes, details, image)
         SELECT ?1, ?2, ?3, COALESCE(MAX(position), -1) + 1, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12 FROM schedule_rows WHERE schedule_id = ?2",
        (&id, schedule, item, known.tag, name, known.location, qty, known.finish, known.spec, known.notes, to_json(&known.details)?, image),
    )?;
    Ok(id)
}

/// What the item already says. Its internal notes stay in the studio, because a contractor reads this.
fn from_item(c: &Connection, project: &Id, kind: ScheduleKind, id: &Id) -> Res<ScheduleRow> {
    let item = one_item(c, id, View::NoCosts)?;
    if item.project_id != *project {
        return Err(Fail::field("item_id", "That item isn't in this project."));
    }
    if kind != ScheduleKind::Other && item.schedule != Some(kind) {
        return Err(Fail::field("item_id", format!("{} isn't marked as {}. If it should be, open the piece and change its schedule.", item.name, kind.said())));
    }
    let room = c.query_row("SELECT name FROM rooms WHERE id = ?", [&item.room_id], |r| r.get(0))?;
    let (mut filled, mut rest) = (BTreeMap::new(), vec![]);
    for (detail, value) in details(&item) {
        match column_for(detail).filter(|key| kind.table().any(|c| c.0 == *key) && !filled.contains_key(*key)) {
            Some(key) => { filled.insert(key.to_owned(), value.to_owned()); }
            None => rest.push(format!("{detail}: {value}")),
        }
    }
    // Tile and paint are bought by the square foot or the gallon, which is on what the piece is made of.
    if let (ScheduleKind::Finishes, [one]) = (kind, &item.components[..]) && one.unit != "ea" {
        filled.insert("amount".into(), format!("{} {}", coord_paper::show::qty(one.qty), one.unit));
    }
    let finish = filled.remove("finish").unwrap_or_default();
    Ok(ScheduleRow { id: Id::new(), item_id: Some(item.id), tag: String::new(), name: item.name, location: room, qty: item.qty, finish, spec: rest.join(", "), notes: String::new(), details: filled, image: None })
}

/// One past the highest number in use, now or in the last issue, so a contractor never sees a tag change meaning.
fn next_tag(c: &Connection, schedule: &Id, prefix: &str) -> Res<String> {
    let s = load(c, schedule)?;
    let old = revisions::latest_rows(c, schedule)?;
    let start = if prefix.is_empty() { String::new() } else { format!("{prefix}-") };
    let highest = s.rows.iter().chain(&old).filter_map(|r| r.tag.strip_prefix(&start)?.parse::<u32>().ok()).max().unwrap_or(0);
    Ok(format!("{start}{}", highest.saturating_add(1)))
}

async fn row_edit(actor: Actor, Path(id): Path<Id>, Body(mut b): Body<ScheduleRowPatch>) -> Res<Json<Schedule>> {
    let qty = b.qty.map(|n| check::count("qty", n)).transpose()?;
    let name = b.name.as_deref().map(|s| check::name("name", s)).transpose()?;
    if b.tag.as_deref().is_some_and(|t| t.trim().is_empty()) {
        return Err(Fail::field("tag", "Every row needs a tag to match the floor plan."));
    }
    let (image, given) = (b.image.take().map(|s| check::id(&s)), b.details.take());
    let t = typed(b)?;
    let out = actor.db.write(move |c| {
        let (kind, alone, was): (ScheduleKind, bool, String) = c.query_row("SELECT s.kind, w.item_id IS NULL AS alone, w.details FROM schedule_rows w JOIN schedules s ON s.id = w.schedule_id WHERE w.id = ?", [&id], |r| Ok((word(r, "kind")?, r.get("alone")?, r.get("details")?)))?;
        if let Some(name) = name.as_deref().filter(|_| alone) {
            refuse_other_kinds(kind, name)?;
        }
        photo(c, "image", image.as_ref().and_then(Option::as_ref))?;
        let mut details: BTreeMap<String, String> = serde_json::from_str(&was).unwrap_or_default();
        details.extend(own_columns(kind, given)?);
        details.retain(|_, v| !v.is_empty());
        let schedule: Id = c.query_row(
            "UPDATE schedule_rows SET details = ?, image = CASE WHEN ? THEN ? ELSE image END, tag = COALESCE(?, tag), name = COALESCE(?, name), location = COALESCE(?, location), qty = COALESCE(?, qty), finish = COALESCE(?, finish), spec = COALESCE(?, spec), notes = COALESCE(?, notes)
             WHERE id = ? RETURNING schedule_id",
            (to_json(&details)?, image.is_some(), image.flatten(), t.tag, name, t.location, qty, t.finish, t.spec, t.notes, id), |r| r.get(0),
        )?;
        load(c, &schedule)
    }).await?;
    Ok(Json(out))
}

async fn row_delete(actor: Actor, Path(id): Path<Id>) -> Res<Json<Schedule>> {
    let out = actor.db.write(move |c| {
        let schedule: Id = c.query_row("DELETE FROM schedule_rows WHERE id = ? RETURNING schedule_id", [id], |r| r.get(0))?;
        load(c, &schedule)
    }).await?;
    Ok(Json(out))
}

async fn issue_it(actor: Actor, Path(id): Path<Id>, Body(b): Body<IssueIn>) -> Res<Json<Schedule>> {
    let who = (actor.id, actor.name);
    let out = actor.db.write(move |c| {
        issue(c, &id, &b, &who.0, By::Person(&who.0, &who.1))?;
        load(c, &id)
    }).await?;
    Ok(Json(out))
}

pub fn load(c: &Connection, id: &Id) -> Res<Schedule> {
    load_all(c, std::slice::from_ref(id))?.pop().ok_or_else(Fail::not_found)
}

/// Three queries, however many schedules.
pub fn load_all(c: &Connection, ids: &[Id]) -> Res<Vec<Schedule>> {
    let mut rows: HashMap<Id, Vec<ScheduleRow>> = HashMap::new();
    let mut q = c.prepare_cached("SELECT w.*, COALESCE(w.image, i.image) AS shown FROM schedule_rows w LEFT JOIN items i ON i.id = w.item_id WHERE w.schedule_id IN rarray(?) ORDER BY w.schedule_id, w.position")?;
    for found in q.query_map([list(ids)], |r| Ok((r.get::<_, Id>("schedule_id")?, row(r)?)))? {
        let (schedule, row) = found?;
        rows.entry(schedule).or_default().push(row);
    }
    let mut issued = revisions::by_schedule(c, ids)?;
    let mut q = c.prepare_cached("SELECT * FROM schedules WHERE id IN rarray(?) ORDER BY rowid")?;
    let heads = q.query_map([list(ids)], |r| Ok((r.get::<_, Id>("id")?, r.get("project_id")?, r.get("name")?, r.get("prefix")?, word::<ScheduleKind>(r, "kind")?)))?.collect::<Result<Vec<_>, _>>()?;
    Ok(heads.into_iter().map(|(id, project_id, name, prefix, kind)| {
        let rows = rows.remove(&id).unwrap_or_default();
        let (revisions, last) = issued.remove(&id).unwrap_or_default();
        let changes = if revisions.is_empty() { vec![] } else { changes(kind, &last, &rows) };
        Schedule { id, project_id, name, kind, columns: kind.columns(), prefix, rows, revisions, changes }
    }).collect())
}

fn row(r: &Row) -> rusqlite::Result<ScheduleRow> {
    Ok(ScheduleRow {
        id: r.get("id")?, item_id: r.get("item_id")?, tag: r.get("tag")?, name: r.get("name")?, location: r.get("location")?, qty: r.get("qty")?,
        finish: r.get("finish")?, spec: r.get("spec")?, notes: r.get("notes")?, details: json(r, "details")?, image: r.get("shown")?,
    })
}
