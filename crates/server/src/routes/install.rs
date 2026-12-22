//! Will it be here on install day? Every piece still on its way, and what could go wrong, in words.
use crate::access::{Actor, Api, Who};
use crate::db::today;
use crate::error::Res;
use crate::model::maybe_word;
use axum::Json;
use axum::extract::Path;
use coord_core::types::*;
use jiff::civil::Date;
use rusqlite::{Connection, Row};

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/install", Who::Member, plan)
}

/// Everything that decides whether one component makes it.
struct Piece { stage: OrderStage, damaged: bool, eta: Option<Date> }

async fn plan(actor: Actor, Path(id): Path<Id>) -> Res<Json<InstallPlan>> {
    let out = actor.db.read(move |c| {
        let date: Option<Day> = c.prepare_cached("SELECT install_date FROM projects WHERE id = ?")?.query_row([&id], |r| r.get(0))?;
        Ok(InstallPlan { lines: lines(c, &id, date.as_deref())?, date })
    }).await?;
    Ok(Json(out))
}

fn lines(c: &Connection, project: &Id, date: Option<&str>) -> Res<Vec<InstallLine>> {
    let (install, today) = (date.and_then(day), day(&today(c)?).unwrap_or_default());
    let mut q = c.prepare_cached(
        "SELECT k.id, k.item_id, k.name, k.damaged, i.name AS item_name, r.name AS room, b.stage,
           (SELECT COUNT(*) FROM components o WHERE o.item_id = i.id) AS parts,
           COALESCE((SELECT MAX(s.eta) FROM shipments s WHERE s.po_id = k.po_id AND s.eta IS NOT NULL), p.eta) AS eta
         FROM items i JOIN rooms r ON r.id = i.room_id JOIN components k ON k.item_id = i.id JOIN board_columns b ON b.id = k.column_id
         LEFT JOIN pos p ON p.id = k.po_id
         WHERE i.project_id = ? AND b.stage <> 'installed' ORDER BY r.position, i.position, k.position",
    )?;
    let row = |r: &Row| {
        let eta: Option<Day> = r.get("eta")?;
        let piece = Piece { stage: maybe_word(r, "stage")?.unwrap_or(OrderStage::ToOrder), damaged: r.get("damaged")?, eta: eta.as_deref().and_then(day) };
        let (state, why) = verdict(&piece, install, today);
        let (item, part): (String, String) = (r.get("item_name")?, r.get("name")?);
        let name = if r.get::<_, u32>("parts")? == 1 || item.eq_ignore_ascii_case(&part) { item } else { format!("{item}: {part}") };
        Ok(InstallLine { component_id: r.get("id")?, item_id: r.get("item_id")?, room: r.get("room")?, name, state, eta, why })
    };
    let mut lines: Vec<InstallLine> = q.query_map([project], row)?.collect::<Result<_, _>>()?;
    lines.sort_by_key(|l| match l.state {
        InstallState::AtRisk => 0,
        InstallState::NotOrdered => 1,
        InstallState::OnTheWay => 2,
        InstallState::Ready | InstallState::Installed => 3,
    });
    Ok(lines)
}

fn day(s: &str) -> Option<Date> {
    s.parse().ok()
}

fn verdict(p: &Piece, install: Option<Date>, today: Date) -> (InstallState, String) {
    use InstallState::{AtRisk, NotOrdered, OnTheWay, Ready};
    if p.damaged {
        return (AtRisk, "Arrived damaged, and the replacement isn't here yet".into());
    }
    if p.stage == OrderStage::Received {
        return (Ready, "Here and in good condition".into());
    }
    if p.stage == OrderStage::ToOrder {
        let left = install.map(|i| gap(today, i)).filter(|n| *n >= 0);
        return (NotOrdered, left.map_or("Not ordered yet".into(), |n| if n == 0 { "Not ordered yet, and install is today".into() } else { format!("Not ordered yet, and install is in {}", days(n)) }));
    }
    let Some(eta) = p.eta else { return (AtRisk, "No arrival date yet".into()) };
    let on = when(eta, today);
    if eta < today {
        return (AtRisk, format!("Was due {on}, and it isn't here yet"));
    }
    let Some(install) = install else { return (OnTheWay, format!("Arrives {on}")) };
    match gap(install, eta) {
        0 => (OnTheWay, format!("Arrives {on}, on install day")),
        n if n > 0 => (AtRisk, format!("Arrives {on}, {} after install", days(n))),
        n => (OnTheWay, format!("Arrives {on}, {} before install", days(-n))),
    }
}

/// Days from one date to another.
fn gap(from: Date, to: Date) -> i32 {
    (to - from).get_days()
}

/// "Dec 20", with the year only when it isn't this one.
fn when(d: Date, today: Date) -> String {
    d.strftime(if d.year() == today.year() { "%b %-d" } else { "%b %-d, %Y" }).to_string()
}

/// "one day", "five days", "12 days".
fn days(n: i32) -> String {
    const WORDS: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    let word = usize::try_from(n - 1).ok().and_then(|i| WORDS.get(i)).map_or_else(|| n.to_string(), |w| (*w).to_owned());
    format!("{word} day{}", if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_why_in_words() {
        let d = |s: &str| day(s).unwrap();
        let says = |stage, damaged, eta: Option<&str>, install: Option<&str>| verdict(&Piece { stage, damaged, eta: eta.map(d) }, install.map(d), d("2026-12-01"));
        let shipped = |eta, install| says(OrderStage::Shipped, false, eta, install);
        let install = Some("2026-12-15");
        assert_eq!(shipped(Some("2026-12-20"), install), (InstallState::AtRisk, "Arrives Dec 20, five days after install".into()));
        assert_eq!(shipped(Some("2026-12-14"), install), (InstallState::OnTheWay, "Arrives Dec 14, one day before install".into()));
        assert_eq!(shipped(Some("2026-12-15"), install), (InstallState::OnTheWay, "Arrives Dec 15, on install day".into()));
        assert_eq!(shipped(Some("2027-01-15"), install), (InstallState::AtRisk, "Arrives Jan 15, 2027, 31 days after install".into()));
        assert_eq!(shipped(Some("2026-11-28"), install), (InstallState::AtRisk, "Was due Nov 28, and it isn't here yet".into()));
        assert_eq!(shipped(None, install), (InstallState::AtRisk, "No arrival date yet".into()));
        assert_eq!(shipped(Some("2026-12-20"), None), (InstallState::OnTheWay, "Arrives Dec 20".into()));
        assert_eq!(says(OrderStage::Received, false, None, install).0, InstallState::Ready);
        assert_eq!(says(OrderStage::Received, true, None, install).0, InstallState::AtRisk);
        assert_eq!(says(OrderStage::ToOrder, false, None, install), (InstallState::NotOrdered, "Not ordered yet, and install is in 14 days".into()));
    }
}
