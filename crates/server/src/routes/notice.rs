//! What Coord looks at to fill the Daybook: the projects that are under way, and how a sentence about them is put together.
use crate::db::{now, today};
use crate::error::{Fail, Res};
use crate::model::{View, word};
use coord_core::types::*;
use coord_paper::show;
use jiff::civil::Date;
use rusqlite::{Connection, Row};
use std::collections::HashMap;

pub struct Place {
    pub name: String, pub color: String, pub client: String, pub lead: Option<Id>, pub install: Option<Date>, pub pending: bool,
    pub contract: ContractStatus, pub contract_sent: Option<At>, pub upfront: Cents, pub upfront_done: bool, pub received: Cents, pub rate: Option<Cents>,
}

/// One look at the studio, or at one project of it. Every query runs once, however many projects there are.
pub struct Look<'a> {
    pub c: &'a Connection,
    project: Option<&'a Id>,
    pub view: View,
    /// Who is reading. Without it, cards that are only for one person stay out.
    pub me: Option<&'a Id>,
    pub places: HashMap<Id, Place>,
    pub today: Date,
    pub now: At,
    pub ack_days: i64,
    pub proposal_days: i64,
    pub prepaid: bool,
    pub upfront_name: String,
}

fn date(s: Option<String>) -> Option<Date> {
    s.and_then(|s| s.parse().ok())
}
/// A stored day.
pub fn read_day(r: &Row, col: &str) -> rusqlite::Result<Option<Date>> {
    Ok(date(r.get(col)?))
}

impl<'a> Look<'a> {
    pub fn new(c: &'a Connection, project: Option<&'a Id>, view: View, me: Option<&'a Id>) -> Res<Self> {
        let (ack_days, proposal_days, prepaid, name): (i64, i64, bool, String) = c.prepare_cached("SELECT ack_days, proposal_days, billing = 'prepaid', upfront_name FROM studio")?
            .query_row([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let today = today(c)?.parse().map_err(|_| Fail::internal("daybook", "today"))?;
        let mut look = Self { c, project, view, me, places: HashMap::new(), today, now: now(), ack_days, proposal_days, prepaid, upfront_name: name.to_lowercase() };
        let rows = look.each(
            "SELECT p.*, upfront_waived OR upfront_paid IS NOT NULL OR (SELECT billing FROM studio) = 'plain' AS upfront_done,
               (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = p.id AND kind = 'upfront') AS received
             FROM projects p WHERE p.status <> 'archived'", "p.id", "",
            |r| Ok((r.get::<_, Id>("id")?, place(r)?)),
        )?;
        look.places = rows.into_iter().collect();
        Ok(look)
    }

    /// Runs a query that has a WHERE, narrowed to the project when there is one.
    pub fn each<T>(&self, select: &str, project: &str, after: &str, row: impl FnMut(&Row) -> rusqlite::Result<T>) -> Res<Vec<T>> {
        let narrow = if self.project.is_some() { format!("AND {project} = ?1") } else { "AND ?1 IS NULL".into() };
        let mut q = self.c.prepare_cached(&format!("{select} {narrow} {after}"))?;
        Ok(q.query_map([self.project], row)?.collect::<Result<_, _>>()?)
    }

    /// Most of a card, ready for its words. `None` when the project is put away.
    pub fn card(&self, kind: CardKind, about: &str, project: &Id, rank: u32, title: String, detail: String) -> Option<Card> {
        let place = self.places.get(project)?;
        Some(Card { project_id: Some(project.clone()), project_name: Some(place.name.clone()), project_color: Some(place.color.clone()), ..blank(kind, about, rank, title, detail) })
    }

    pub fn days_since(&self, at: At) -> i64 {
        (self.now.0 - at.0).max(0) / 86_400
    }
    pub fn days_until(&self, day: Date) -> i64 {
        i64::from((day - self.today).get_days())
    }
    /// "today", "tomorrow", "Thursday", then "January 8".
    pub fn when(&self, day: Date) -> String {
        match self.days_until(day) {
            0 => "today".into(),
            1 => "tomorrow".into(),
            2..=6 => day.strftime("%A").to_string(),
            _ => show::day(&day.to_string()),
        }
    }
}

/// A card that isn't about a project.
pub fn blank(kind: CardKind, about: &str, rank: u32, title: String, detail: String) -> Card {
    Card {
        key: format!("{}:{about}", kind.as_str()), kind, project_id: None, project_name: None, project_color: None, title, detail, assignee: None,
        item_id: None, component_id: None, po_id: None, proposal_id: None, task: None, memo_file: None, cutting_file: None, color: None, was: None, now: None, rank,
    }
}

fn place(r: &Row) -> rusqlite::Result<Place> {
    Ok(Place {
        name: r.get("name")?, color: r.get("color")?, client: r.get("client_name")?, lead: r.get("lead")?, install: read_day(r, "install_date")?,
        pending: word::<ProjectStatus>(r, "status")? == ProjectStatus::Pending, contract: word(r, "contract_status")?, contract_sent: r.get::<_, Option<i64>>("contract_sent")?.map(At),
        upfront: Cents(r.get("upfront")?), upfront_done: r.get("upfront_done")?, received: Cents(r.get("received")?), rate: r.get::<_, Option<i64>>("rate")?.map(Cents),
    })
}

/// "6 days", "1 day".
pub fn days(n: i64) -> String {
    if n == 1 { "1 day".into() } else { format!("{n} days") }
}

/// The part of a name people say out loud: "Tight-back sofa, 96 in" is the tight-back sofa.
pub fn short(name: &str) -> &str {
    name.split(',').next().map_or(name, str::trim)
}

/// "Table lamp", "Table lamp and Mirror", "Table lamp, Mirror and 3 more".
pub fn things(names: &[&str]) -> String {
    let mut seen: Vec<String> = vec![];
    for n in names.iter().map(|n| short(n).to_owned()) {
        if !seen.contains(&n) {
            seen.push(n);
        }
    }
    if seen.len() > 3 {
        let more = seen.len() - 2;
        seen.truncate(2);
        seen.push(format!("{more} more"));
    }
    show::join(&seen)
}

/// Time as people say it, down to the minute.
pub fn about(t: Secs) -> String {
    show::hours(Secs(t.0.max(0) / 60 * 60))
}

/// A place in the pile: the group first, then how pressing it is inside that group.
pub fn rank(group: u32, within: i64) -> u32 {
    group * 100 + u32::try_from(within.clamp(0, 99)).unwrap_or(99)
}
