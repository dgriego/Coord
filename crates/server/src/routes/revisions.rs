//! What the contractor holds, and what's different since. An issued revision never changes.
use crate::check;
use crate::db::{list, now};
use crate::error::{Fail, Res};
use crate::model::{By, log};
use crate::routes::schedules::load;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, types::Type};
use std::collections::HashMap;

/// Reads a stored JSON column.
pub fn json<T: serde::de::DeserializeOwned>(r: &Row, col: &str) -> rusqlite::Result<T> {
    let s: String = r.get(col)?;
    serde_json::from_str(&s).map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, e.into()))
}

pub fn revision(r: &Row) -> rusqlite::Result<Revision> {
    Ok(Revision { number: r.get("number")?, issued: At(r.get("issued")?), by: r.get("by")?, note: r.get("note")?, changes: json(r, "changes")? })
}

type Issued = (Vec<Revision>, Vec<ScheduleRow>);

/// Each schedule's revisions, newest first, and the rows of the newest.
pub fn by_schedule(c: &Connection, ids: &[Id]) -> Res<HashMap<Id, Issued>> {
    let mut q = c.prepare_cached(
        "SELECT v.schedule_id, v.number, v.issued, v.by, v.note, v.changes, CASE WHEN v.number = (SELECT MAX(number) FROM revisions WHERE schedule_id = v.schedule_id) THEN v.rows ELSE '[]' END AS rows
         FROM revisions v WHERE v.schedule_id IN rarray(?) ORDER BY v.schedule_id, v.number DESC",
    )?;
    let mut out: HashMap<Id, Issued> = HashMap::new();
    for found in q.query_map([list(ids)], |r| Ok((r.get::<_, Id>("schedule_id")?, revision(r)?, json::<Vec<ScheduleRow>>(r, "rows")?)))? {
        let (schedule, revision, rows) = found?;
        let (revisions, last) = out.entry(schedule).or_default();
        revisions.push(revision);
        last.extend(rows);
    }
    Ok(out)
}

pub fn latest_rows(c: &Connection, schedule: &Id) -> Res<Vec<ScheduleRow>> {
    let rows = c.prepare_cached("SELECT rows FROM revisions WHERE schedule_id = ? ORDER BY number DESC LIMIT 1")?.query_row([schedule], |r| json(r, "rows")).optional()?;
    Ok(rows.unwrap_or_default())
}

/// What's different, row by row, in words.
pub fn changes(kind: ScheduleKind, before: &[ScheduleRow], after: &[ScheduleRow]) -> Vec<RowChange> {
    let old: HashMap<&Id, &ScheduleRow> = before.iter().map(|r| (&r.id, r)).collect();
    let say = |r: &ScheduleRow, what: String| RowChange { row_id: r.id.clone(), tag: r.tag.clone(), name: r.name.clone(), what, reason: String::new(), day: None };
    let mut out: Vec<RowChange> = after.iter().filter_map(|r| match old.get(&r.id) {
        None => Some(say(r, "Added".into())),
        Some(o) => Some(differences(kind, o, r)).filter(|d| !d.is_empty()).map(|d| say(r, d.join(", "))),
    }).collect();
    out.extend(before.iter().filter(|o| !after.iter().any(|r| r.id == o.id)).map(|o| say(o, "Removed".into())));
    out
}

fn differences(kind: ScheduleKind, old: &ScheduleRow, new: &ScheduleRow) -> Vec<String> {
    let mut out: Vec<String> = kind.table().filter_map(|(key, label, _)| {
        let (was, now) = (old.cell(key), new.cell(key));
        let field = match key { "name" => "Name", "location" => "Location", "qty" => "Quantity", _ => label };
        (was != now).then(|| in_words(field, &was, &now))
    }).collect();
    if old.image != new.image {
        out.push(match (&old.image, &new.image) { (None, _) => "Photo added", (_, None) => "Photo removed", _ => "New photo" }.into());
    }
    out
}

/// "Quantity 10 → 12". Long text only says that it changed, because the row itself is right there.
fn in_words(field: &str, a: &str, b: &str) -> String {
    const LONG: usize = 80;
    match (a, b) {
        ("", b) if b.chars().count() <= LONG => format!("{field} added: {b}"),
        ("", _) => format!("{field} added"),
        (_, "") => format!("{field} removed"),
        (a, b) if a.chars().count().max(b.chars().count()) <= LONG => format!("{field} {a} → {b}"),
        _ => format!("{field} changed"),
    }
}

/// Gives the contractor this version. After the first, every change says why and when.
pub fn issue(c: &Transaction, id: &Id, b: &IssueIn, person: &str, by: By) -> Res<()> {
    let s = load(c, id)?;
    let note = check::text("note", &b.note, 1000)?;
    if s.rows.is_empty() && s.revisions.is_empty() {
        return Err(Fail::conflict("Add at least one row before issuing this."));
    }
    let last = s.revisions.first().map_or(0, |r| r.number);
    if last > 0 && s.changes.is_empty() {
        return Err(Fail::conflict(format!("Nothing has changed since revision {last}.")));
    }
    let explained = s.changes.into_iter().map(|change| explain(change, &b.reasons)).collect::<Res<Vec<_>>>()?;
    let number = last + 1;
    c.execute(
        "INSERT INTO revisions (schedule_id, number, issued, by, note, rows, changes) VALUES (?, ?, ?, ?, ?, ?, ?)",
        (id, number, now().0, person, note, to_json(&s.rows)?, to_json(&explained)?),
    )?;
    log(c, Some(&s.project_id), by, &format!("issued {}, revision {number}", s.name), Some(format!("schedule:{id}")), false)
}

fn explain(change: RowChange, reasons: &[ChangeReason]) -> Res<RowChange> {
    let missing = || Fail::field("reasons", format!("Say why {} changed, and when.", change.tag));
    let given = reasons.iter().find(|r| r.row_id == change.row_id).ok_or_else(missing)?;
    let reason = check::text("reasons", &given.reason, 500)?;
    let day = check::day("reasons", &given.day)?;
    if reason.is_empty() || day.is_none() {
        return Err(missing());
    }
    Ok(RowChange { reason, day, ..change })
}

pub fn to_json<T: serde::Serialize + ?Sized>(v: &T) -> Res<String> {
    serde_json::to_string(v).map_err(|e| Fail::internal("revision", e))
}
