//! What happens to one line of an order: cuttings, moving along the board, arriving.
use crate::check;
use crate::db::{list, now};
use crate::error::{Fail, Res};
use crate::model::{By, advance, log, maybe_word, word};
use crate::routes::ordering::refresh;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction};

/// A component and the order it's on.
pub struct Line { name: String, item: Id, item_name: String, project: Id, com: bool, damaged: bool, cfa: CfaStatus, lot: String, stage: Option<OrderStage>, po: Option<Id> }

impl Line {
    fn target(&self) -> Option<String> {
        Some(format!("item:{}", self.item))
    }
}

/// `po` is only set once that order was sent.
fn lines(c: &Connection, ids: &[Id]) -> Res<Vec<Line>> {
    let mut q = c.prepare_cached(
        "SELECT k.id, k.name, k.item_id, i.name AS item_name, i.project_id, k.com, k.damaged, k.cfa, k.cfa_lot, b.stage, p.id AS po
         FROM components k JOIN items i ON i.id = k.item_id LEFT JOIN board_columns b ON b.id = k.column_id LEFT JOIN pos p ON p.id = k.po_id AND p.status <> 'draft' WHERE k.id IN rarray(?)",
    )?;
    let rows = q.query_map([list(ids)], |r| {
        Ok(Line {
            name: r.get("name")?, item: r.get("item_id")?, item_name: r.get("item_name")?, project: r.get("project_id")?,
            com: r.get("com")?, damaged: r.get("damaged")?, cfa: word(r, "cfa")?, lot: r.get("cfa_lot")?, stage: maybe_word(r, "stage")?, po: r.get("po")?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn line(c: &Connection, id: &Id) -> Res<Line> {
    lines(c, std::slice::from_ref(id))?.pop().ok_or_else(Fail::not_found)
}

/// Fabric doesn't leave the mill until its cutting is approved.
pub fn cuttings_approved(c: &Connection, components: &[Id]) -> Res<()> {
    let waiting: Option<String> = c.prepare_cached("SELECT name FROM components WHERE id IN rarray(?) AND com AND cfa <> 'approved' LIMIT 1")?.query_row([list(components)], |r| r.get(0)).optional()?;
    match waiting {
        Some(name) => Err(Fail::conflict(format!("{name} can't ship until its cutting is approved."))),
        None => Ok(()),
    }
}

/// Moves a line on the board by hand, either way, within what has really happened.
pub fn shift(c: &Transaction, id: &Id, column: &Id, by: By) -> Res<()> {
    let k = line(c, id)?;
    let (to, name): (OrderStage, String) = c.query_row("SELECT stage, name FROM board_columns WHERE id = ?", [column], |r| Ok((word(r, "stage")?, r.get("name")?)))?;
    let from = k.stage.ok_or_else(|| Fail::conflict("This isn't cleared to order yet. The client pays first."))?;
    match (&k.po, to) {
        (None, OrderStage::ToOrder) => {}
        (None, _) => return Err(Fail::conflict("Send its purchase order first. Then it moves along the board.")),
        (Some(_), OrderStage::ToOrder) => return Err(Fail::conflict("This is on an order the vendor already has. Cancel that order to start again.")),
        (Some(_), _) => {}
    }
    if to >= OrderStage::Shipped {
        cuttings_approved(c, std::slice::from_ref(id))?;
    }
    if to == OrderStage::Installed && k.damaged {
        return Err(Fail::conflict(format!("{} arrived damaged. Mark the new one as here first.", k.name)));
    }
    let received = (to >= OrderStage::Received).then(|| now().0);
    c.execute("UPDATE components SET column_id = ?1, received = CASE WHEN ?2 IS NULL THEN NULL ELSE COALESCE(received, ?2) END WHERE id = ?3", (column, received, id))?;
    if let Some(po) = &k.po {
        refresh(c, po)?;
    }
    if from == to {
        return Ok(());
    }
    log(c, Some(&k.project), by, &format!("moved {} to {name}", k.name), k.target(), false)
}

/// A cutting to compare with the memo sample. A new one replaces one that was refused.
pub fn add_cutting(c: &Transaction, id: &Id, file: &Id, lot: &str, by: By) -> Res<Id> {
    let k = can_take_cutting(c, id)?;
    let lot = check::text("lot", lot, 100)?;
    c.query_row("SELECT 1 FROM files WHERE id = ? AND NOT private", [file], |_| Ok(())).optional()?
        .ok_or_else(|| Fail::field("file_id", "That photo isn't here any more. Add it again."))?;
    c.execute("UPDATE components SET cfa = 'review', cfa_lot = ?, cfa_note = '', cutting_file = ? WHERE id = ?", (&lot, file, id))?;
    let of_lot = of_lot(&lot);
    log(c, Some(&k.project), by, &format!("added a cutting for {}{of_lot}", k.name), k.target(), false)?;
    Ok(k.item)
}

/// People type "4471" or "Lot 4471".
fn of_lot(lot: &str) -> String {
    match lot {
        "" => String::new(),
        lot if lot.to_lowercase().starts_with("lot") => format!(", {lot}"),
        lot => format!(", lot {lot}"),
    }
}

/// Checked before a photo is stored, so a refused one leaves nothing behind.
pub fn can_take_cutting(c: &Connection, id: &Id) -> Res<Line> {
    let k = line(c, id)?;
    match k.cfa {
        _ if !k.com => Err(Fail::conflict("Only fabric that ships to a workroom needs a cutting.")),
        _ if k.po.is_none() => Err(Fail::conflict("Send its purchase order first. Then the vendor sends a cutting.")),
        CfaStatus::Approved => Err(Fail::conflict("This fabric already has an approved cutting.")),
        _ => Ok(k),
    }
}

/// The studio's answer. The vendor sees the note on a refused one.
pub fn judge(c: &Transaction, id: &Id, b: &CfaIn, by: By) -> Res<Id> {
    let k = line(c, id)?;
    let note = check::text("note", b.note.as_deref().unwrap_or_default(), 1000)?;
    if k.cfa != CfaStatus::Review {
        return Err(Fail::conflict("There's no new cutting to decide on."));
    }
    if !b.approve && note.is_empty() {
        return Err(Fail::field("note", "Say what's off, so the vendor gets the next one right."));
    }
    let (cfa, verb) = if b.approve { (CfaStatus::Approved, "approved") } else { (CfaStatus::Rejected, "refused") };
    c.execute("UPDATE components SET cfa = ?, cfa_note = ? WHERE id = ?", (cfa.as_str(), &note, id))?;
    let of_lot = of_lot(&k.lot);
    let why = if b.approve { String::new() } else { format!(": {note}") };
    log(c, Some(&k.project), by, &format!("{verb} the cutting for {}{of_lot}{why}", k.name), k.target(), false)?;
    Ok(k.item)
}

/// It's here. Damaged ones stay flagged until they come in again in good condition. Returns the items.
pub fn receive(c: &Transaction, b: &ReceiveIn, by: By) -> Res<Vec<Id>> {
    let note = check::text("note", &b.note, 1000)?;
    let photo = b.photo.as_deref().and_then(check::id);
    if b.component_ids.is_empty() || b.component_ids.len() > 1000 {
        return Err(Fail::field("component_ids", "Pick what arrived."));
    }
    if let Some(photo) = &photo {
        c.query_row("SELECT 1 FROM files WHERE id = ? AND NOT private", [photo], |_| Ok(())).optional()?.ok_or_else(|| Fail::field("photo", "That photo isn't here any more. Add it again."))?;
    }
    cuttings_approved(c, &b.component_ids)?;
    let lines = lines(c, &b.component_ids)?;
    if lines.is_empty() {
        return Err(Fail::not_found());
    }
    if let Some(early) = lines.iter().find(|k| k.po.is_none()) {
        return Err(Fail::conflict(format!("{} hasn't been ordered yet, so it can't be received.", early.name)));
    }
    c.execute(
        "UPDATE components SET received = ?, damaged = ?, receive_note = ?, receive_photo = COALESCE(?, receive_photo) WHERE id IN rarray(?)",
        (now().0, b.damaged, &note, photo, list(&b.component_ids)),
    )?;
    advance(c, &b.component_ids, OrderStage::Received)?;
    let (how, why) = if b.damaged { (" damaged", if note.is_empty() { String::new() } else { format!(": {note}") }) } else { ("", String::new()) };
    let (person, who) = match by { By::Person(id, name) => (Some(id), name), By::Outside(name) => (None, name) };
    for k in &lines {
        let by = person.map_or(By::Outside(who), |id| By::Person(id, who));
        log(c, Some(&k.project), by, &format!("received {} for {}{how}{why}", k.name, k.item_name), k.target(), false)?;
    }
    let mut pos: Vec<&Id> = lines.iter().filter_map(|k| k.po.as_ref()).collect();
    pos.sort();
    pos.dedup();
    pos.into_iter().try_for_each(|po| refresh(c, po))?;
    let mut items: Vec<Id> = lines.into_iter().map(|k| k.item).collect();
    items.sort();
    items.dedup();
    Ok(items)
}
