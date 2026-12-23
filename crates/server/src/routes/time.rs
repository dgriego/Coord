//! Design time: entries, one timer per person, and what the first payment still covers.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{new_id, now, today, zone};
use crate::error::{Fail, Res};
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::money::{billable, hours_covered};
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, Transaction};

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/time", Who::Member, list)
        .post("/api/projects/{id}/time", Who::Member, add)
        .patch("/api/time/{id}", Who::Member, edit)
        .delete("/api/time/{id}", Who::Member, remove)
        .post("/api/timer", Who::Member, start)
        .post("/api/timer/stop", Who::Member, stop)
}

#[derive(serde::Serialize)]
struct ProjectTime { summary: TimeSummary, entries: Vec<TimeEntry> }

fn entry(r: &Row) -> rusqlite::Result<TimeEntry> {
    Ok(TimeEntry {
        id: r.get("id")?, project_id: r.get("project_id")?, person: r.get("person_id")?, task: r.get("task")?, day: r.get("day")?,
        time: Secs(r.get("time")?), billed: Secs(r.get("billed")?), billable: r.get("billable")?, invoice_id: r.get("invoice_id")?,
    })
}

fn one(c: &Connection, id: &Id) -> Res<TimeEntry> {
    Ok(c.prepare_cached("SELECT * FROM time_entries WHERE id = ?")?.query_row([id], entry)?)
}

/// Two queries. Time that isn't billable counts in the total and nowhere else.
pub fn summary(c: &Connection, project: &Id) -> Res<TimeSummary> {
    let (budget, rate, prepaid, received) = c.prepare_cached(
        "SELECT p.budget, p.rate, s.billing = 'prepaid', (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = p.id AND kind = 'upfront')
         FROM projects p, studio s WHERE p.id = ?",
    )?.query_row([project], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, bool>(2)?, r.get::<_, i64>(3)?)))?;
    let (total, billable, unbilled) = c.prepare_cached(
        "SELECT COALESCE(SUM(time), 0), COALESCE(SUM(billed) FILTER (WHERE billable), 0), COALESCE(SUM(billed) FILTER (WHERE billable AND invoice_id IS NULL), 0)
         FROM time_entries WHERE project_id = ?",
    )?.query_row([project], |r| Ok((Secs(r.get(0)?), Secs(r.get(1)?), Secs(r.get(2)?))))?;
    // Without a rate, nobody can say how many hours the payment buys.
    let covered = rate.filter(|_| prepaid).map(|rate| hours_covered(Cents(received), Cents(rate)));
    Ok(TimeSummary { total, billable, unbilled, budget: budget.map(Secs), covered, used: covered.map(|_| billable) })
}

async fn list(actor: Actor, Path(id): Path<Id>) -> Res<Json<ProjectTime>> {
    let out = actor.db.read(move |c| {
        let summary = summary(c, &id)?;
        let entries = c.prepare_cached("SELECT * FROM time_entries WHERE project_id = ? ORDER BY day DESC, rowid DESC")?.query_map([&id], entry)?.collect::<Result<_, _>>()?;
        Ok(ProjectTime { summary, entries })
    }).await?;
    Ok(Json(out))
}

/// Rounds up to today's increment and keeps both, so a later change to the setting never moves an old entry.
fn save(c: &Transaction, e: TimeEntry) -> Res<TimeEntry> {
    let increment: u32 = c.prepare_cached("SELECT increment_min FROM studio")?.query_row([], |r| r.get(0))?;
    let e = TimeEntry { billed: billable(e.time, increment), ..e };
    c.prepare_cached("INSERT INTO time_entries (id, project_id, person_id, task, day, time, billed, increment_min, billable) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")?
        .execute((&e.id, &e.project_id, &e.person, &e.task, &e.day, e.time.0, e.billed.0, increment, e.billable))?;
    Ok(e)
}

fn some_time(time: Secs) -> Res<Secs> {
    if check::secs("time", time)? == 0 {
        return Err(Fail::field("time", "Add some time first."));
    }
    Ok(time)
}

fn a_day(day: &str) -> Res<Day> {
    check::day("day", day)?.ok_or_else(|| Fail::field("day", "Pick a day."))
}

async fn add(actor: Actor, Path(project_id): Path<Id>, Body(b): Body<TimeIn>) -> Res<Json<TimeEntry>> {
    let (task, day, time) = (check::text("task", &b.task, 200)?, a_day(&b.day)?, some_time(b.time)?);
    let person = b.person.unwrap_or_else(|| actor.id.clone());
    if person != actor.id && !actor.owner {
        return Err(Fail::forbidden());
    }
    let out = actor.db.write(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&project_id], |_| Ok(()))?;
        super::projects::known_people(c, "person", std::slice::from_ref(&person))?;
        save(c, TimeEntry { id: new_id(), project_id, person, task, day, time, billed: time, billable: b.billable, invoice_id: None })
    }).await?;
    Ok(Json(out))
}

/// The entry, when this person may change it and no invoice has it yet.
fn open_entry(c: &Connection, actor: &str, owner: bool, id: &Id) -> Res<TimeEntry> {
    let e = one(c, id)?;
    if e.person != actor && !owner {
        return Err(Fail::new(StatusCode::FORBIDDEN, "forbidden", "You can only change your own time. An owner can change anyone's."));
    }
    if let Some(invoice) = &e.invoice_id {
        let number: u32 = c.prepare_cached("SELECT number FROM invoices WHERE id = ?")?.query_row([invoice], |r| r.get(0))?;
        return Err(Fail::conflict(format!("This time is on invoice {number}, so it can't change. If the invoice is still a draft, delete it first.")));
    }
    Ok(e)
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<TimePatch>) -> Res<Json<TimeEntry>> {
    let task = b.task.map(|s| check::text("task", &s, 200)).transpose()?;
    let day = b.day.map(|s| a_day(&s)).transpose()?;
    let time = b.time.map(some_time).transpose()?;
    let out = actor.db.write(move |c| {
        let e = open_entry(c, &actor.id, actor.owner, &id)?;
        let billed = match time {
            Some(t) if t != e.time => billable(t, c.prepare_cached("SELECT increment_min FROM time_entries WHERE id = ?")?.query_row([&id], |r| r.get(0))?),
            _ => e.billed,
        };
        c.prepare_cached("UPDATE time_entries SET task = COALESCE(?, task), day = COALESCE(?, day), time = COALESCE(?, time), billed = ?, billable = COALESCE(?, billable) WHERE id = ?")?
            .execute((task, day, time.map(|t| t.0), billed.0, b.billable, &id))?;
        one(c, &id)
    }).await?;
    Ok(Json(out))
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    actor.db.write(move |c| {
        open_entry(c, &actor.id, actor.owner, &id)?;
        Ok(c.prepare_cached("DELETE FROM time_entries WHERE id = ?")?.execute([&id])?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn running(c: &Connection, person: &Id) -> Res<Option<Timer>> {
    Ok(c.prepare_cached("SELECT project_id, task, started FROM timers WHERE person_id = ?")?
        .query_row([person], |r| Ok(Timer { project_id: r.get(0)?, task: r.get(1)?, started: At(r.get(2)?) })).optional()?)
}

/// Anything shorter was a slip of the hand, not work. Rounding up would still bill it.
const LEAST: i64 = 60;

/// Turns the timer off and saves what it measured, on the day it was started. Under a minute, there is nothing to save.
fn finish(c: &Transaction, person: &Id, t: Timer) -> Res<Option<TimeEntry>> {
    c.prepare_cached("DELETE FROM timers WHERE person_id = ?")?.execute([person])?;
    // The clock can be set back while a timer runs, and that saves nothing either.
    let time = Secs(now().0 - t.started.0);
    if time.0 < LEAST {
        return Ok(None);
    }
    let day = match jiff::Timestamp::from_second(t.started.0) {
        Ok(at) => at.to_zoned_datetime(zone(c)?).date().to_string(),
        Err(_) => today(c)?,
    };
    save(c, TimeEntry { id: new_id(), project_id: t.project_id, person: person.clone(), task: t.task, day, time, billed: time, billable: true, invoice_id: None }).map(Some)
}

async fn start(actor: Actor, Body(b): Body<TimerIn>) -> Res<Json<Timer>> {
    let task = check::text("task", &b.task, 200)?;
    let out = actor.db.write(move |c| {
        c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([&b.project_id], |_| Ok(()))?;
        match running(c, &actor.id)? {
            // A second click on the same thing isn't a second piece of work.
            Some(t) if t.project_id == b.project_id && t.task == task => return Ok(t),
            Some(t) => {
                finish(c, &actor.id, t)?;
            }
            None => {}
        }
        let t = Timer { project_id: b.project_id, task, started: now() };
        c.prepare_cached("INSERT INTO timers (person_id, project_id, task, started) VALUES (?, ?, ?, ?)")?.execute((&actor.id, &t.project_id, &t.task, t.started.0))?;
        Ok(t)
    }).await?;
    Ok(Json(out))
}

async fn stop(actor: Actor, Body(b): Body<TimerStopIn>) -> Res<Json<Option<TimeEntry>>> {
    let task = b.task.map(|s| check::text("task", &s, 200)).transpose()?;
    let out = actor.db.write(move |c| {
        let Some(t) = running(c, &actor.id)? else { return Ok(None) };
        if b.discard {
            c.prepare_cached("DELETE FROM timers WHERE person_id = ?")?.execute([&actor.id])?;
            return Ok(None);
        }
        let task = task.unwrap_or(t.task);
        finish(c, &actor.id, Timer { task, ..t })
    }).await?;
    Ok(Json(out))
}
