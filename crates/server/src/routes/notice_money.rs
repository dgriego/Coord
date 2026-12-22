//! Cards about budgets, freight and hours. Every amount in them is one the client could see.
use crate::error::Res;
use crate::model::{Pick, View, items};
use crate::routes::billing::FREIGHT_AGREED;
use crate::routes::notice::{Look, about, rank, short};
use coord_core::money::hours_covered;
use coord_core::types::*;
use coord_paper::show::{join, money};

pub fn cards(look: &Look) -> Res<Vec<Card>> {
    let mut out = over_budget(look)?;
    if look.view == View::WithCosts {
        out.extend(freight(look)?);
        if look.prepaid {
            out.extend(hours_low(look)?);
        }
    }
    Ok(out)
}

fn freight(look: &Look) -> Res<Vec<Card>> {
    let rows = look.each(
        &format!("SELECT i.id, i.project_id, i.name, i.color, {FREIGHT_AGREED} AS agreed, i.freight_actual FROM items i WHERE i.freight_actual IS NOT NULL AND i.freight_decision IS NULL AND i.freight_actual <> agreed"),
        "i.project_id", "ORDER BY i.rowid",
        |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, Cents(r.get(4)?), Cents(r.get(5)?))),
    )?;
    Ok(rows.into_iter().filter_map(|(id, project, name, color, was, now)| {
        let over = now > was;
        let by = if over { now - was } else { was - now };
        let title = format!("{} freight came in {} {}", short(&name), money(by), if over { "over" } else { "under" });
        let ask = if over { "Bill the difference, or let the studio cover it." } else { "Give the difference back on the next invoice, or keep it simple and leave it." };
        let card = look.card(CardKind::Freight, &id, &project, rank(26, 0), title, format!("You estimated {} and it cost {}. {ask}", money(was), money(now)))?;
        Some(Card { item_id: Some(id), color: Some(color), was: Some(was), now: Some(now), ..card })
    }).collect())
}

/// Nearly used means a fifth is left. Once it's all used, the card stays while there are hours to invoice.
fn hours_low(look: &Look) -> Res<Vec<Card>> {
    let rows = look.each(
        "SELECT p.id, (SELECT SUM(billed) FROM time_entries WHERE project_id = p.id AND billable) AS used, (SELECT SUM(billed) FROM time_entries WHERE project_id = p.id AND billable AND invoice_id IS NULL) AS unbilled
         FROM projects p WHERE p.status = 'active' AND p.rate > 0", "p.id", "",
        |r| Ok((r.get::<_, Id>(0)?, Secs(r.get::<_, Option<i64>>(1)?.unwrap_or(0)), Secs(r.get::<_, Option<i64>>(2)?.unwrap_or(0)))),
    )?;
    Ok(rows.into_iter().filter_map(|(id, used, unbilled)| {
        let p = look.places.get(&id)?;
        let covered = hours_covered(p.received, p.rate?);
        let left = Secs(covered.0 - used.0);
        if covered.0 == 0 || left.0 * 5 > covered.0 || (left.0 <= 0 && unbilled.0 == 0) {
            return None;
        }
        let first = &look.upfront_name;
        let (group, title, detail) = if left.0 > 0 {
            (27, format!("{} has {} of prepaid time left", p.name, about(left)), format!("The {first} covers {} and {} is used. A good moment to tell them what comes next.", about(covered), about(used)))
        } else if left.0 == 0 {
            (24, format!("{} has used its whole {first}", p.name), format!("All {} it covers are spent. Hours from here on go on an invoice.", about(covered)))
        } else {
            (24, format!("{} is {} past its {first}", p.name, about(Secs(-left.0))), format!("It covered {} and you've put in {}. The rest can go on an invoice.", about(covered), about(used)))
        };
        look.card(CardKind::HoursLow, &id, &id, rank(group, 0), title, detail)
    }).collect())
}

struct Room { id: Id, project: Id, name: String, budget: Cents }

/// Client prices against each room's budget, added up the way the project's own page does.
fn over_budget(look: &Look) -> Res<Vec<Card>> {
    let rooms = look.each("SELECT r.id, r.project_id, r.name, r.budget FROM rooms r WHERE r.budget > 0", "r.project_id", "ORDER BY r.project_id, r.position",
        |r| Ok(Room { id: r.get(0)?, project: r.get(1)?, name: r.get(2)?, budget: Cents(r.get(3)?) }))?;
    let ids = look.each("SELECT i.id FROM rooms r JOIN items i ON i.room_id = r.id WHERE r.budget > 0 AND (i.client <> 'declined' OR i.cleared IS NOT NULL)", "r.project_id", "", |r| r.get::<_, Id>(0))?;
    let items = if ids.is_empty() { vec![] } else { items(look.c, Pick::Ids(&ids), View::NoCosts)? };
    let over: Vec<(&Room, Cents)> = rooms.iter().map(|r| (r, items.iter().filter(|i| i.room_id == r.id).map(|i| i.price).sum())).filter(|(r, planned)| *planned > r.budget).collect();
    Ok(over.chunk_by(|a, b| a.0.project == b.0.project).filter_map(|rooms| over_card(look, rooms)).collect())
}

fn over_card(look: &Look, rooms: &[(&Room, Cents)]) -> Option<Card> {
    let project = &rooms[0].0.project;
    let make = |title, detail| look.card(CardKind::OverBudget, project, project, rank(29, 0), title, detail);
    if let [(room, planned)] = rooms {
        let detail = format!("The pieces add up to {} against a budget of {}. Swap something, or tell the client before they add it up themselves.", money(*planned), money(room.budget));
        let card = make(format!("{} is {} over budget", room.name, money(*planned - room.budget)), detail)?;
        return Some(Card { was: Some(room.budget), now: Some(*planned), ..card });
    }
    let by: Vec<String> = rooms.iter().map(|(r, planned)| format!("{} by {}", r.name, money(*planned - r.budget))).collect();
    make(format!("{} rooms are over budget", rooms.len()), format!("{}. Swap something, or tell the client before they add it up themselves.", join(&by)))
}
