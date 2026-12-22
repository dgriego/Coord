//! What can happen to a purchase order: made, sent, acknowledged, shipped, cancelled.
use crate::check;
use crate::db::{list, new_id, now};
use crate::error::{Fail, Res};
use crate::model::{By, advance, column_for, log, maybe_word, word};
use crate::routes::receiving::cuttings_approved;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use std::collections::{BTreeMap, HashSet};

fn target(po: &Id) -> Option<String> {
    Some(format!("po:{po}"))
}

pub struct Head { project: Id, vendor: String, code: String, status: PoStatus }

fn head(c: &Connection, po: &Id) -> Res<Head> {
    Ok(c.prepare_cached("SELECT p.project_id, p.code, p.status, v.name FROM pos p JOIN vendors v ON v.id = p.vendor_id WHERE p.id = ?")?
        .query_row([po], |r| Ok(Head { project: r.get("project_id")?, vendor: r.get("name")?, code: r.get("code")?, status: word(r, "status")? }))?)
}

/// An order the vendor has and hasn't been called off.
pub fn live(c: &Connection, po: &Id) -> Res<Head> {
    let head = head(c, po)?;
    match head.status {
        PoStatus::Draft => Err(Fail::conflict("Send this order first.")),
        PoStatus::Cancelled => Err(Fail::conflict("This order was cancelled.")),
        _ => Ok(head),
    }
}

pub fn components(c: &Connection, po: &Id) -> Res<Vec<Id>> {
    Ok(c.prepare_cached("SELECT id FROM components WHERE po_id = ?")?.query_map([po], |r| r.get(0))?.collect::<Result<_, _>>()?)
}

struct Ready { id: Id, vendor: Id, ship_to: String }

/// One draft for each vendor and address, from what's cleared to order. No ids means everything that's ready.
/// Adds to a draft that already fits. Returns the drafts it touched.
pub fn generate(c: &Transaction, project: &Id, ids: &[Id]) -> Res<Vec<Id>> {
    let mut groups: BTreeMap<(Id, String), Vec<Id>> = BTreeMap::new();
    for k in ready(c, project, ids)? {
        groups.entry((k.vendor, k.ship_to)).or_default().push(k.id);
    }
    if groups.is_empty() {
        return Err(Fail::conflict("Nothing is ready to order. Items are ready once the client has paid for them."));
    }
    groups.into_iter().map(|((vendor, ship_to), parts)| {
        let po = draft_for(c, project, &vendor, &ship_to)?;
        c.prepare_cached("UPDATE components SET po_id = ? WHERE id IN rarray(?)")?.execute((&po, list(&parts)))?;
        Ok(po)
    }).collect()
}

fn ready(c: &Transaction, project: &Id, ids: &[Id]) -> Res<Vec<Ready>> {
    let mut q = c.prepare_cached(
        "SELECT k.id, k.vendor_id, i.name, COALESCE(k.po_id IS NULL AND b.stage = 'to_order', 0) AS ready,
           CASE WHEN k.ship_to <> '' THEN k.ship_to WHEN s.ship_to <> '' THEN s.ship_to ELSE s.address END AS ship_to
         FROM items i JOIN components k ON k.item_id = i.id JOIN studio s LEFT JOIN board_columns b ON b.id = k.column_id
         WHERE i.project_id = ?1 AND (?2 OR k.id IN rarray(?3)) ORDER BY i.position, k.position",
    )?;
    let all = ids.is_empty();
    let rows = q.query_map(params![project, all, list(ids)], |r| {
        let part = (r.get("id")?, r.get("vendor_id")?, r.get("ship_to")?);
        Ok((r.get("ready")?, r.get("name")?, part))
    })?.collect::<Result<Vec<(bool, String, (Id, Option<Id>, String))>, _>>()?;
    let mut out = vec![];
    for (ready, item, part) in rows {
        match (ready, part) {
            (false, _) if all => {}
            (false, _) => return Err(Fail::conflict(format!("{item} isn't ready to order. It's either not paid for yet or already on an order."))),
            (true, (_, None, _)) => return Err(Fail::conflict(format!("Part of {item} has no vendor yet. Add one, then order it."))),
            (true, (id, Some(vendor), ship_to)) => out.push(Ready { id, vendor, ship_to }),
        }
    }
    if !all && out.len() != ids.iter().collect::<HashSet<_>>().len() {
        return Err(Fail::field("component_ids", "Some of these aren't in this project any more. Reload to see what's ready."));
    }
    Ok(out)
}

fn draft_for(c: &Transaction, project: &Id, vendor: &Id, ship_to: &str) -> Res<Id> {
    let open = c.prepare_cached("SELECT id FROM pos WHERE project_id = ? AND vendor_id = ? AND ship_to = ? AND status = 'draft'")?
        .query_row((project, vendor, ship_to), |r| r.get(0)).optional()?;
    if let Some(id) = open {
        return Ok(id);
    }
    let id = new_id();
    c.prepare_cached("INSERT INTO pos (id, project_id, vendor_id, code, ship_to, created) VALUES (?1, ?2, ?3, 'draft-' || ?1, ?4, ?5)")?.execute((&id, project, vendor, ship_to, now().0))?;
    Ok(id)
}

/// Gives the order its number. From here its lines are fixed, and fabric waits for a cutting.
pub fn send(c: &Transaction, po: &Id, by: By) -> Res<()> {
    let head = head(c, po)?;
    if head.status != PoStatus::Draft {
        return Err(Fail::conflict("This order has already been sent."));
    }
    let parts = components(c, po)?;
    if parts.is_empty() {
        return Err(Fail::conflict("There's nothing on this order. Delete it, or add something to it first."));
    }
    let (code, n): (String, u32) = c.query_row("UPDATE projects SET po_seq = po_seq + 1 WHERE id = ? RETURNING code, po_seq", [&head.project], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let code = format!("{code}-{n:02}");
    c.execute("UPDATE pos SET code = ?, status = 'sent', sent = ? WHERE id = ?", (&code, now().0, po))?;
    c.execute("UPDATE components SET cfa = 'waiting' WHERE po_id = ? AND com AND cfa = 'off'", [po])?;
    advance(c, &parts, OrderStage::Sent)?;
    log(c, Some(&head.project), by, &format!("sent {code} to {}", head.vendor), target(po), false)
}

/// The vendor has the order and says when. Doing it again updates what they said.
pub fn ack(c: &Transaction, po: &Id, b: AckIn, by: By) -> Res<()> {
    let head = live(c, po)?;
    let vendor_ref = b.vendor_ref.map(|s| check::text("vendor_ref", &s, 200)).transpose()?;
    let eta = b.eta.map(|s| check::day("eta", &s)).transpose()?;
    let file = b.file.as_deref().and_then(check::id);
    if let Some(file) = &file {
        // An acknowledgment shows what the studio pays.
        let found = c.execute("UPDATE files SET private = 1 WHERE id = ?", [file])?;
        if found == 0 {
            return Err(Fail::field("file", "That file isn't here any more. Add it again."));
        }
    }
    c.execute(
        "UPDATE pos SET vendor_ref = COALESCE(?, vendor_ref), ack_file = COALESCE(?, ack_file), eta = CASE WHEN ? THEN ? ELSE eta END WHERE id = ?",
        params![vendor_ref, file, eta.is_some(), eta.clone().flatten(), po],
    )?;
    advance(c, &components(c, po)?, OrderStage::Acknowledged)?;
    refresh(c, po)?;
    let first = head.status == PoStatus::Sent;
    let when = eta.flatten().map(|d| nice(&d));
    let text = match (first, when) {
        (true, Some(day)) => format!("acknowledged {}, arriving {day}", head.code),
        (true, None) => format!("acknowledged {}", head.code),
        (false, Some(day)) => format!("changed when {} arrives to {day}", head.code),
        (false, None) => format!("added details to {}", head.code),
    };
    log(c, Some(&head.project), by, &text, target(po), first)
}

/// "Jan 19".
fn nice(day: &str) -> String {
    day.parse::<jiff::civil::Date>().map_or_else(|_| day.to_owned(), |d| d.strftime("%b %-d").to_string())
}

/// Everything on the order is on its way.
pub fn ship(c: &Transaction, po: &Id, b: ShipmentIn, by: By) -> Res<()> {
    let head = live(c, po)?;
    let (carrier, number) = (check::name("carrier", &b.carrier)?, check::text("number", &b.number, 100)?);
    let day = |f, d: Option<Day>| check::day(f, d.as_deref().unwrap_or_default());
    let (shipped, eta) = (day("shipped", b.shipped)?, day("eta", b.eta)?);
    let note = check::text("note", b.note.as_deref().unwrap_or_default(), 1000)?;
    let count: u32 = c.query_row("SELECT COUNT(*) FROM shipments WHERE po_id = ?", [po], |r| r.get(0))?;
    if count >= 100 {
        return Err(Fail::conflict("This order already has 100 shipments."));
    }
    let parts = components(c, po)?;
    cuttings_approved(c, &parts)?;
    c.execute("INSERT INTO shipments (id, po_id, carrier, number, shipped, eta, note) VALUES (?, ?, ?, ?, ?, ?, ?)", (new_id(), po, &carrier, number, shipped, eta, note))?;
    advance(c, &parts, OrderStage::Shipped)?;
    refresh(c, po)?;
    log(c, Some(&head.project), by, &format!("shipped {} with {carrier}", head.code), target(po), false)
}

/// Takes a shipment back, for one added by mistake. With none left, nothing is on its way.
pub fn unship(c: &Transaction, shipment: &Id, by: By) -> Res<Id> {
    let po: Id = c.query_row("DELETE FROM shipments WHERE id = ? RETURNING po_id", [shipment], |r| r.get(0))?;
    let head = live(c, &po)?;
    c.execute(
        "UPDATE components SET column_id = ?1 WHERE po_id = ?2 AND column_id IN (SELECT id FROM board_columns WHERE stage = 'shipped') AND NOT EXISTS (SELECT 1 FROM shipments WHERE po_id = ?2)",
        (column_for(c, OrderStage::Acknowledged)?, &po),
    )?;
    refresh(c, &po)?;
    log(c, Some(&head.project), by, &format!("removed a shipment from {}", head.code), target(&po), false)?;
    Ok(po)
}

/// Calls the order off. Its lines can be ordered again, and new fabric means a new cutting.
pub fn cancel(c: &Transaction, po: &Id, by: By) -> Res<()> {
    let head = live(c, po)?;
    let here: bool = c.query_row("SELECT EXISTS (SELECT 1 FROM components WHERE po_id = ? AND received IS NOT NULL)", [po], |r| r.get(0))?;
    if here {
        return Err(Fail::conflict("Part of this order has already arrived, so it can't be cancelled."));
    }
    // The order lets go of its lines, so the history is what remembers them.
    let (first, more): (String, i64) = c.query_row("SELECT COALESCE(MIN(name), ''), COUNT(*) - 1 FROM components WHERE po_id = ?", [po], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let what = if more > 0 { format!("{first} and {more} more") } else { first };
    c.execute(
        "UPDATE components SET po_id = NULL, column_id = ?, cfa = 'off', cfa_lot = '', cfa_note = '', cutting_file = NULL WHERE po_id = ?",
        (column_for(c, OrderStage::ToOrder)?, po),
    )?;
    c.execute("UPDATE pos SET status = 'cancelled' WHERE id = ?", [po])?;
    log(c, Some(&head.project), by, &format!("cancelled {}, {what}", head.code), target(po), false)
}

/// An order is as far along as its slowest line.
pub fn refresh(c: &Transaction, po: &Id) -> Res<()> {
    let mut q = c.prepare_cached("SELECT b.stage FROM components k JOIN board_columns b ON b.id = k.column_id WHERE k.po_id = ?")?;
    let stages = q.query_map([po], |r| maybe_word::<OrderStage>(r, "stage"))?.collect::<Result<Vec<_>, _>>()?;
    let status = match stages.into_iter().flatten().min() {
        None => return Ok(()),
        Some(OrderStage::ToOrder | OrderStage::Sent) => PoStatus::Sent,
        Some(OrderStage::Acknowledged | OrderStage::Making) => PoStatus::Acknowledged,
        Some(OrderStage::Shipped) => PoStatus::Shipped,
        Some(OrderStage::Received | OrderStage::Installed) => PoStatus::Received,
    };
    c.prepare_cached(
        "UPDATE pos SET status = ?1, acknowledged = CASE WHEN ?1 = 'sent' THEN NULL ELSE COALESCE(acknowledged, ?2) END WHERE id = ?3 AND status NOT IN ('draft', 'cancelled')",
    )?.execute((status.as_str(), now().0, po))?;
    Ok(())
}
