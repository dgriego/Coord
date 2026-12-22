//! The Daybook: what needs someone today, found by Coord and said plainly.
//! `notice` holds what the cards have in common; its siblings write them.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::zone;
use crate::error::{Fail, Res};
use crate::model::{View, word};
use crate::routes::notice::{Look, about, blank, rank, read_day};
use crate::routes::notice_orders::Arrivals;
use crate::routes::{notice_clients, notice_money, notice_orders};
use axum::Json;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row};
use std::collections::{HashMap, HashSet};

const DAY: i64 = 86_400;
const LONG_TIMER: i64 = 8 * 3600;
/// Ways an entry in the activity list starts when it settled something in the pile.
const SETTLED: [&str; 7] = ["approved the cutting", "refused the cutting", "received ", "sent ", "recorded ", "waived ", "marked the contract"];

pub fn routes(api: Api) -> Api {
    api.get("/api/daybook", Who::Member, show).post("/api/daybook/snooze", Who::Member, snooze).delete("/api/daybook/snooze/{key}", Who::Member, bring_back)
}

#[derive(serde::Deserialize)]
struct Ask { mine: Option<String> }

async fn show(actor: Actor, Query(q): Query<Ask>) -> Res<Json<Daybook>> {
    let mine = q.mine.as_deref() == Some("1");
    Ok(Json(actor.db.clone().read(move |c| read(c, &actor.id, View::of(actor.sees_costs), mine)).await?))
}

/// Everything waiting, most urgent first, and what arrives soon.
fn gather(look: &Look) -> Res<(Vec<Card>, Arrivals)> {
    let (mut cards, arriving) = notice_orders::cards(look)?;
    cards.extend(notice_clients::cards(look)?);
    cards.extend(notice_money::cards(look)?);
    cards.extend(tasks(look)?);
    cards.extend(long_timer(look)?);
    cards.sort_by(|a, b| (a.rank, &a.project_name, &a.key).cmp(&(b.rank, &b.project_name, &b.key)));
    Ok((cards, arriving))
}

/// The cards for one project's hub, most urgent first.
pub fn for_project(c: &Connection, project: &Id, view: View) -> Res<Vec<Card>> {
    Ok(gather(&Look::new(c, Some(project), view, None)?)?.0)
}

/// How many things wait on the studio, by project. Tasks count once they're overdue.
pub fn counts(c: &Connection) -> Res<HashMap<Id, u32>> {
    let look = Look::new(c, None, View::WithCosts, None)?;
    let today = look.today.to_string();
    let mut out = HashMap::new();
    for card in gather(&look)?.0 {
        let waits = card.task.is_none_or(|t| t.due.is_some_and(|due| due < today));
        if let Some(project) = card.project_id.filter(|_| waits) {
            *out.entry(project).or_insert(0) += 1;
        }
    }
    Ok(out)
}

pub fn read(c: &Connection, me: &Id, view: View, mine: bool) -> Res<Daybook> {
    let look = Look::new(c, None, view, Some(me))?;
    let (mut cards, mut arriving) = gather(&look)?;
    let theirs: Option<HashSet<Id>> = if mine { Some(projects_of(&look, me)?) } else { None };
    let on = |project: Option<&Id>| theirs.as_ref().is_none_or(|t| project.is_some_and(|p| t.contains(p)));
    // Something given to a person is that person's. The rest belongs to everyone on the project.
    cards.retain(|k| match &k.assignee { Some(who) if mine => who == me, _ => on(k.project_id.as_ref()) });
    arriving.retain(|(project, _)| on(Some(project)));

    let hidden = c.prepare_cached("SELECT key FROM snoozes WHERE person_id = ? AND until > ?")?.query_map((me, look.today.to_string()), |r| r.get(0))?.collect::<Result<HashSet<String>, _>>()?;
    let before = cards.len();
    cards.retain(|k| !hidden.contains(&k.key));
    let good_news = good_news(&look)?.into_iter().filter(|(project, _)| project.is_none() || on(project.as_ref())).map(|(_, row)| row).take(6).collect();
    Ok(Daybook {
        snoozed: u32::try_from(before - cards.len()).unwrap_or(u32::MAX), cards, cleared_today: cleared_today(&look, me)?, good_news,
        arriving: arriving.into_iter().map(|(_, row)| row).take(8).collect(),
    })
}

fn projects_of(look: &Look, me: &Id) -> Res<HashSet<Id>> {
    let mut out: HashSet<Id> = look.places.iter().filter(|(_, p)| p.lead.as_ref() == Some(me)).map(|(id, _)| id.clone()).collect();
    for id in look.c.prepare_cached("SELECT project_id FROM project_team WHERE person_id = ?")?.query_map([me], |r| r.get(0))? {
        out.insert(id?);
    }
    Ok(out)
}

fn task(r: &Row) -> rusqlite::Result<Task> {
    let (item, po): (Option<Id>, Option<Id>) = (r.get("item_id")?, r.get("po_id")?);
    Ok(Task {
        id: r.get("id")?, project_id: r.get("project_id")?, name: r.get("name")?, due: r.get("due")?, priority: word(r, "priority")?, assignee: r.get("assignee")?,
        link_kind: if item.is_some() { Some(LinkKind::Item) } else { po.as_ref().map(|_| LinkKind::Po) }, link_id: item.or(po), link_label: r.get("label")?, done: None,
    })
}

/// High priority, or due within three days.
fn tasks(look: &Look) -> Res<Vec<Card>> {
    let soon = look.today.saturating_add(jiff::Span::new().days(3));
    let rows = look.each(
        &format!(
            "SELECT t.*, COALESCE(i.name, p.code) AS label FROM tasks t LEFT JOIN items i ON i.id = t.item_id LEFT JOIN pos p ON p.id = t.po_id
             WHERE t.done IS NULL AND (t.priority = 'high' OR t.due <= '{soon}')"
        ),
        "t.project_id", "ORDER BY t.due, t.rowid", |r| Ok((task(r)?, read_day(r, "due")?)),
    )?;
    Ok(rows.into_iter().filter_map(|(t, due)| {
        let high = t.priority == Priority::High;
        let left = due.map(|d| look.days_until(d));
        let (place, detail) = match left {
            Some(n) if n < 0 => (rank(15, 99 + n), format!("This was due {}.", if n == -1 { "yesterday".into() } else { format!("{} days ago", -n) })),
            Some(0) => (rank(if high { 15 } else { 19 }, 99), "Due today.".into()),
            Some(n) => (rank(if n <= 3 { 25 } else { 31 }, n * 10 - i64::from(high)), format!("Due {}.", due.map(|d| look.when(d)).unwrap_or_default())),
            None => (rank(31, 99), "Marked important, with no date yet.".into()),
        };
        let card = match &t.project_id {
            Some(project) => look.card(CardKind::Task, &t.id, project, place, t.name.clone(), detail)?,
            None => blank(CardKind::Task, &t.id, place, t.name.clone(), detail),
        };
        Some(Card { assignee: t.assignee.clone(), task: Some(t), ..card })
    }).collect())
}

/// Only for the person whose timer it is.
fn long_timer(look: &Look) -> Res<Option<Card>> {
    let Some(me) = look.me else { return Ok(None) };
    let row = look.c.prepare_cached("SELECT project_id, task, started FROM timers WHERE person_id = ? AND started < ?")?
        .query_row((me, look.now.0 - LONG_TIMER), |r| Ok((r.get::<_, Id>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))).optional()?;
    let Some((project, task, started)) = row else { return Ok(None) };
    let on = Secs((look.now.0 - started) / 3600 * 3600);
    let what = look.places.get(&project).map_or_else(String::new, |p| if task.is_empty() { p.name.clone() } else { format!("{task}, {}", p.name) });
    let card = look.card(CardKind::LongTimer, me, &project, rank(13, 0), format!("Your timer has been on for {}", about(on).replace(" h", " hours")), format!("It's counting toward {what}. Set it to the time you really worked, or throw it away."));
    Ok(card.map(|k| Card { assignee: Some(me.clone()), ..k }))
}

fn good_news(look: &Look) -> Res<Vec<(Option<Id>, DaybookRow)>> {
    let mut q = look.c.prepare_cached("SELECT project_id, who, text, target FROM activity WHERE good = 1 AND at > ? ORDER BY at DESC, n DESC LIMIT 30")?;
    let rows = q.query_map([look.now.0 - DAY], |r| {
        let (project, who, text): (Option<Id>, String, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let color = project.as_ref().and_then(|p| look.places.get(p)).map(|p| p.color.clone());
        Ok((project, DaybookRow { text: format!("{who} {text}"), target: r.get(3)?, project_color: color }))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Tasks they finished today, and things they settled. Looks back over the last few hundred entries at most.
fn cleared_today(look: &Look, me: &Id) -> Res<u32> {
    let start = look.today.to_zoned_datetime(zone(look.c)?).map_err(|_| Fail::internal("daybook", "midnight"))?.timestamp().as_second();
    let tasks: usize = look.c.prepare_cached("SELECT COUNT(*) FROM tasks WHERE done >= ? AND done_by = ?")?.query_row((start, me), |r| r.get(0))?;
    let mut q = look.c.prepare_cached("SELECT text FROM (SELECT text, at, person FROM activity ORDER BY n DESC LIMIT 500) WHERE at >= ? AND person = ?")?;
    let texts = q.query_map((start, me), |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    let settled = texts.iter().filter(|t| SETTLED.iter().any(|s| t.starts_with(s))).count();
    Ok(u32::try_from(tasks + settled).unwrap_or(u32::MAX))
}

/// Puts a card away for one person until a day comes.
async fn snooze(actor: Actor, Body(b): Body<SnoozeIn>) -> Res<StatusCode> {
    let known = b.key.split_once(':').is_some_and(|(kind, about)| kind.parse::<CardKind>().is_ok() && !about.is_empty() && about.len() <= 64);
    if !known {
        return Err(Fail::field("key", "That card isn't here any more."));
    }
    let until = b.until.map(|d| check::day("until", &d)).transpose()?.flatten();
    actor.db.write(move |c| {
        let today = crate::db::today(c)?;
        let tomorrow = today.parse::<jiff::civil::Date>().ok().and_then(|d| d.tomorrow().ok()).map(|d| d.to_string()).unwrap_or_default();
        let until = until.unwrap_or(tomorrow);
        if until <= today {
            return Err(Fail::field("until", "Pick a day after today."));
        }
        c.execute("DELETE FROM snoozes WHERE person_id = ? AND until <= ?", (&actor.id, &today))?;
        Ok(c.execute("INSERT INTO snoozes (person_id, key, until) VALUES (?, ?, ?) ON CONFLICT DO UPDATE SET until = excluded.until", (&actor.id, b.key, until))?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Undoes `snooze`.
async fn bring_back(actor: Actor, Path(key): Path<String>) -> Res<StatusCode> {
    actor.db.write(move |c| Ok(c.execute("DELETE FROM snoozes WHERE person_id = ? AND key = ?", (&actor.id, key))?)).await?;
    Ok(StatusCode::NO_CONTENT)
}
