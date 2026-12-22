//! What an item is made of. The whole list is saved at once; what's on a sent order can't move.
use crate::check;
use crate::db::{list, new_id};
use crate::error::{Fail, Res};
use crate::model::{column_for, maybe_word};
use coord_core::types::*;
use rusqlite::{Connection, Row, Transaction, named_params};
use std::collections::{HashMap, HashSet};

/// A component as it arrived, checked.
pub struct Wanted { id: Option<Id>, name: String, vendor: Option<Id>, qty: i64, unit: String, cost: Option<i64>, com: bool, ship_to: String }

/// `sees_costs` off means the cost someone sent is ignored, never saved.
pub fn check_all(parts: Vec<ComponentIn>, sees_costs: bool) -> Res<Vec<Wanted>> {
    if parts.len() > 50 {
        return Err(Fail::field("components", "An item can have up to 50 parts."));
    }
    let wanted: Vec<Wanted> = parts.into_iter().map(|p| check_one(p, sees_costs)).collect::<Res<_>>()?;
    let ids: Vec<&Id> = wanted.iter().filter_map(|w| w.id.as_ref()).collect();
    if ids.iter().collect::<HashSet<_>>().len() < ids.len() {
        return Err(Fail::field("components", "The same part is listed twice."));
    }
    Ok(wanted)
}

fn check_one(p: ComponentIn, sees_costs: bool) -> Res<Wanted> {
    let qty = check::milli("qty", p.qty)?;
    if qty == 0 {
        return Err(Fail::field("qty", "Use a quantity above zero."));
    }
    let unit = check::text("unit", &p.unit, 20)?;
    let cost = p.unit_cost.filter(|_| sees_costs).map(|v| check::cents("unit_cost", v)).transpose()?;
    Ok(Wanted {
        id: p.id.as_deref().and_then(check::id), name: check::name("name", &p.name)?, vendor: p.vendor_id.as_deref().and_then(check::id), qty,
        unit: if unit.is_empty() { "ea".into() } else { unit }, cost, com: p.com, ship_to: check::text("ship_to", &p.ship_to, 1000)?,
    })
}

/// A component as it is now.
struct Saved { name: String, vendor: Option<Id>, qty: i64, unit: String, cost: i64, ship_to: String, po: Option<Id>, po_code: String, locked: bool }

fn saved(c: &Connection, item: &Id) -> Res<HashMap<Id, Saved>> {
    let row = |r: &Row| {
        let status: Option<PoStatus> = maybe_word(r, "status")?;
        let s = Saved {
            name: r.get("name")?, vendor: r.get("vendor_id")?, qty: r.get("qty")?, unit: r.get("unit")?, cost: r.get("unit_cost")?, ship_to: r.get("ship_to")?,
            po: r.get("po_id")?, po_code: r.get::<_, Option<String>>("code")?.unwrap_or_default(), locked: status.is_some_and(|s| s != PoStatus::Draft),
        };
        Ok((r.get("id")?, s))
    };
    Ok(c.prepare_cached("SELECT k.*, p.status, p.code FROM components k LEFT JOIN pos p ON p.id = k.po_id WHERE k.item_id = ?")?.query_map([item], row)?.collect::<Result<_, _>>()?)
}

fn on_order(code: &str) -> Fail {
    Fail::conflict(format!("{code} was already sent with this on it, so its name, vendor, quantity and cost can't change. Cancel that order first."))
}

/// The code of a sent order this item is on, if any.
pub fn sent_order(c: &Connection, item: &Id) -> Res<Option<String>> {
    Ok(saved(c, item)?.into_values().find(|s| s.locked).map(|s| s.po_code))
}

/// Makes the item's components exactly this list. Existing ones keep their id, order and history.
pub fn replace(c: &Transaction, item: &Id, wanted: Vec<Wanted>) -> Res<()> {
    let before = saved(c, item)?;
    known_vendors(c, &wanted)?;
    let kept: HashSet<&Id> = wanted.iter().filter_map(|w| w.id.as_ref()).collect();
    if let Some(gone) = before.iter().find(|(id, s)| s.locked && !kept.contains(id)) {
        return Err(Fail::conflict(format!("{} was already sent with one of these parts on it, so it can't be removed. Cancel that order first.", gone.1.po_code)));
    }
    let drop: Vec<Id> = before.keys().filter(|id| !kept.contains(id)).cloned().collect();
    if !drop.is_empty() {
        super::trash::keep(c, None, &drop)?;
    }
    c.prepare_cached("DELETE FROM components WHERE id IN rarray(?)")?.execute([list(&drop)])?;
    // Anything new on an item that's already cleared is ready to order too.
    let cleared: bool = c.prepare_cached("SELECT cleared IS NOT NULL FROM items WHERE id = ?")?.query_row([item], |r| r.get(0))?;
    let column = if cleared { Some(column_for(c, OrderStage::ToOrder)?) } else { None };
    for (position, w) in wanted.into_iter().enumerate() {
        match &w.id {
            Some(id) => change(c, before.get(id).ok_or_else(|| Fail::field("components", "One of these parts was removed. Reload to see the latest."))?, id, &w, position)?,
            None => add(c, item, &w, column.as_ref(), position)?,
        }
    }
    drop_empty_drafts(c, &before)
}

fn known_vendors(c: &Connection, wanted: &[Wanted]) -> Res<()> {
    let vendors: HashSet<Id> = wanted.iter().filter_map(|w| w.vendor.clone()).collect();
    let found: usize = c.prepare_cached("SELECT COUNT(*) FROM vendors WHERE id IN rarray(?)")?.query_row([list(&vendors.iter().cloned().collect::<Vec<_>>())], |r| r.get(0))?;
    if found == vendors.len() { Ok(()) } else { Err(Fail::field("vendor_id", "Pick a vendor from the list.")) }
}

fn add(c: &Transaction, item: &Id, w: &Wanted, column: Option<&Id>, position: usize) -> Res<()> {
    c.prepare_cached("INSERT INTO components (id, item_id, vendor_id, column_id, name, qty, unit, unit_cost, com, ship_to, position) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?
        .execute((new_id(), item, &w.vendor, column, &w.name, w.qty, &w.unit, w.cost.unwrap_or(0), w.com, &w.ship_to, position))?;
    Ok(())
}

fn change(c: &Transaction, s: &Saved, id: &Id, w: &Wanted, position: usize) -> Res<()> {
    // The unit is part of the quantity: 2 yd isn't 2 ea.
    let same = s.name == w.name && s.vendor == w.vendor && s.qty == w.qty && s.unit == w.unit && w.cost.is_none_or(|cost| cost == s.cost);
    if s.locked && !same {
        return Err(on_order(&s.po_code));
    }
    // A draft order is for one vendor and one address. A part that no longer fits goes back to be ordered.
    let leaves = !s.locked && (s.vendor != w.vendor || s.ship_to != w.ship_to);
    c.prepare_cached(
        "UPDATE components SET name = :name, vendor_id = :vendor, qty = :qty, unit = :unit, unit_cost = COALESCE(:cost, unit_cost), com = :com, ship_to = :ship_to,
         position = :position, po_id = CASE WHEN :leaves THEN NULL ELSE po_id END WHERE id = :id",
    )?.execute(named_params! {
        ":name": w.name, ":vendor": w.vendor, ":qty": w.qty, ":unit": w.unit, ":cost": w.cost, ":com": w.com, ":ship_to": w.ship_to, ":position": position, ":leaves": leaves, ":id": id,
    })?;
    Ok(())
}

/// A draft order with nothing left on it has no reason to exist.
fn drop_empty_drafts(c: &Transaction, before: &HashMap<Id, Saved>) -> Res<()> {
    let pos: Vec<Id> = before.values().filter(|s| !s.locked).filter_map(|s| s.po.clone()).collect();
    c.prepare_cached("DELETE FROM pos WHERE id IN rarray(?) AND status = 'draft' AND NOT EXISTS (SELECT 1 FROM components WHERE po_id = pos.id)")?.execute([list(&pos)])?;
    Ok(())
}

/// Removes every component, for an item about to be deleted.
pub fn clear_out(c: &Transaction, item: &Id) -> Res<()> {
    let before = saved(c, item)?;
    c.prepare_cached("DELETE FROM components WHERE item_id = ?")?.execute([item])?;
    drop_empty_drafts(c, &before)
}

/// The same parts on another item, as if just picked: nothing ordered, nothing received.
pub fn copy(c: &Transaction, from: &Id, to: &Id) -> Res<()> {
    let ids: Vec<Id> = c.prepare_cached("SELECT id FROM components WHERE item_id = ?")?.query_map([from], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let mut add = c.prepare_cached(
        "INSERT INTO components (id, item_id, vendor_id, name, qty, unit, unit_cost, com, ship_to, position, memo_file)
         SELECT ?, ?, vendor_id, name, qty, unit, unit_cost, com, ship_to, position, memo_file FROM components WHERE id = ?",
    )?;
    for id in ids {
        add.execute((new_id(), to, id))?;
    }
    Ok(())
}
