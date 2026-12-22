//! A proposal's life after the draft: sent, answered, signed, paid.
use crate::check;
use crate::db::{list, now};
use crate::error::{Fail, Res};
use crate::model::{By, clear_to_order, log};
use crate::routes::payments::record;
use crate::routes::proposals::{create, load, load_rated};
use crate::routes::portal;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Transaction};

fn target(id: &Id) -> Option<String> {
    Some(format!("proposal:{id}"))
}

/// Freezes the lines and the tax rate, and shows them to the client.
pub fn send(c: &Transaction, id: &Id, by: By) -> Res<()> {
    let p = load(c, id)?;
    if p.status != ProposalStatus::Draft {
        return Err(Fail::conflict("This proposal has already been sent."));
    }
    let status: String = c.query_row("SELECT status FROM projects WHERE id = ?", [&p.project_id], |r| r.get(0))?;
    if status != ProjectStatus::Active.as_str() {
        return Err(Fail::conflict("Proposals can go out once the contract is signed and the first payment is in or waived."));
    }
    if p.lines.is_empty() {
        return Err(Fail::conflict("Add at least one item before sending this."));
    }
    let items: Vec<Id> = p.lines.iter().filter_map(|l| l.item_id.clone()).collect();
    refuse_agreed(c, &items)?;
    freeze(c, &p)?;
    replace_older(c, id, &items)?;
    c.execute("UPDATE items SET client = 'proposed', client_note = '' WHERE id IN rarray(?)", [list(&items)])?;
    log(c, Some(&p.project_id), by, &format!("sent proposal {}", p.version), target(id), false)
}

/// Nobody should be asked to pay for the same thing twice.
fn refuse_agreed(c: &Transaction, items: &[Id]) -> Res<()> {
    let agreed: Option<String> = c.query_row(
        "SELECT i.name FROM items i WHERE i.id IN rarray(?) AND (i.cleared IS NOT NULL OR EXISTS (
           SELECT 1 FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id
           WHERE l.item_id = i.id AND l.decision = 'approved' AND p.status IN ('signed', 'paid'))) LIMIT 1",
        [list(items)], |r| r.get(0),
    ).optional()?;
    match agreed {
        Some(name) => Err(Fail::conflict(format!("The client has already agreed to {name}. Take it off this proposal."))),
        None => Ok(()),
    }
}

fn freeze(c: &Transaction, p: &Proposal) -> Res<()> {
    c.execute("DELETE FROM proposal_lines WHERE proposal_id = ? AND item_id IS NULL", [&p.id])?;
    let mut save = c.prepare_cached("UPDATE proposal_lines SET room = ?, name = ?, detail = ?, qty = ?, color = ?, image = ?, price = ?, freight = ? WHERE id = ?")?;
    for l in &p.lines {
        save.execute((&l.room, &l.name, &l.detail, l.qty, &l.color, &l.image, l.price.0, l.freight.0, &l.id))?;
    }
    c.execute("UPDATE proposals SET status = 'sent', sent = ?, tax = (SELECT tax FROM projects WHERE id = project_id) WHERE id = ?", (now().0, &p.id))?;
    Ok(())
}

/// The client only ever has one live question about an item.
fn replace_older(c: &Transaction, id: &Id, items: &[Id]) -> Res<()> {
    let old = c.prepare_cached("SELECT DISTINCT p.id FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id WHERE l.item_id IN rarray(?) AND p.status = 'sent' AND p.id <> ?")?
        .query_map((list(items), id), |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
    c.execute("UPDATE proposals SET status = 'replaced' WHERE id IN rarray(?)", [list(&old)])?;
    // Items only the old one asked about aren't with the client any more.
    c.execute(
        "UPDATE items SET client = 'none', client_note = '' WHERE client IN ('proposed', 'declined') AND id IN (SELECT item_id FROM proposal_lines WHERE proposal_id IN rarray(?))
         AND NOT EXISTS (SELECT 1 FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id WHERE l.item_id = items.id AND p.status = 'sent')",
        [list(&old)],
    )?;
    Ok(())
}

/// The client's answer to one line. It can change until they sign. A no reaches the studio right
/// away; a yes only counts once it's signed.
pub fn decide(c: &Transaction, project: &Id, line: &Id, b: LineDecisionIn) -> Res<()> {
    let comment = check::text("comment", b.comment.as_deref().unwrap_or_default(), 1000)?;
    let (proposal, status, item, name, before): (Id, String, Option<Id>, String, String) = c.query_row(
        "SELECT p.id, p.status, l.item_id, l.name, l.decision FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id WHERE l.id = ? AND p.project_id = ? AND p.status <> 'draft'",
        (line, project), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;
    open(&status)?;
    c.execute("UPDATE proposal_lines SET decision = ?, comment = ? WHERE id = ?", (b.decision.as_str(), &comment, line))?;
    let client = if b.decision == Decision::Declined { ClientState::Declined } else { ClientState::Proposed };
    c.execute("UPDATE items SET client = ?, client_note = ? WHERE id = ?", (client.as_str(), &comment, item))?;
    if b.decision == Decision::Declined && before != Decision::Declined.as_str() {
        log(c, Some(project), By::Outside(&client_name(c, project)?), &format!("said no to {name}"), target(&proposal), false)?;
    }
    Ok(())
}

/// Still waiting for the client.
fn open(status: &str) -> Res<()> {
    match status {
        "sent" => Ok(()),
        "replaced" => Err(Fail::conflict("The studio has sent a newer version of this. Reload the page to see it.")),
        _ => Err(Fail::conflict("This proposal is already signed. Ask the studio if something should change.")),
    }
}

/// The client's name, for the activity list.
pub fn client_name(c: &Connection, project: &Id) -> Res<String> {
    Ok(c.prepare_cached("SELECT client_name FROM projects WHERE id = ?")?.query_row([project], |r| r.get(0))?)
}

/// Typing a name is the signature. It fixes the answers and the total.
pub fn sign(c: &Transaction, project: &Id, id: &Id, b: &SignIn) -> Res<()> {
    let name = check::name("name", &b.name)?;
    let (p, rate) = load_rated(c, std::slice::from_ref(id))?.pop().ok_or_else(Fail::not_found)?;
    if p.project_id != *project || p.status == ProposalStatus::Draft {
        return Err(Fail::not_found());
    }
    open(p.status.as_str())?;
    portal::still(b.seen.as_deref(), &portal::proposal_stamp(&p, rate))?;
    if p.lines.iter().any(|l| l.decision == Decision::Pending) {
        return Err(Fail::conflict("Say yes or no to every item first, then sign."));
    }
    if p.lines.iter().all(|l| l.decision == Decision::Declined) {
        return Err(Fail::conflict("There's nothing to sign, because you said no to everything here. The studio can see your answers and will send a new version."));
    }
    c.execute("UPDATE proposals SET status = 'signed', signed = ?, signed_by = ? WHERE id = ?", (now().0, name, id))?;
    c.execute(
        "UPDATE items SET client = l.decision, client_note = l.comment, qty = l.qty, freight = l.freight,
           agreed_price = CASE l.decision WHEN 'approved' THEN l.price END FROM proposal_lines l WHERE l.item_id = items.id AND l.proposal_id = ?",
        [id],
    )?;
    log(c, Some(project), By::Outside(&client_name(c, project)?), &format!("signed proposal {}", p.version), target(id), true)?;
    settle(c, id)
}

/// A new draft with the same items, for a proposal the client already has. If they signed, that agreement
/// ends here and its prices can move again. Not once money came in or something was cleared to order.
pub fn revise(c: &Transaction, id: &Id, by: By) -> Res<Id> {
    let p = load(c, id)?;
    match p.status {
        ProposalStatus::Sent => {}
        ProposalStatus::Signed if p.received > Cents(0) => return Err(Fail::conflict("The client has already paid part of this. Remove that payment first, or make a new proposal for what's different.")),
        ProposalStatus::Signed => withdraw(c, &p, by)?,
        ProposalStatus::Draft => return Err(Fail::conflict("This is still a draft, so you can change it as it is.")),
        ProposalStatus::Paid => return Err(Fail::conflict("The client has paid for this. Make a new proposal for what's different.")),
        ProposalStatus::Replaced => return Err(Fail::conflict("There's already a newer version of this.")),
    }
    let item_ids = theirs(c, &p)?;
    create(c, &p.project_id, ProposalIn { item_ids, note: Some(p.note) })
}

/// The items this proposal still speaks for. One the client turned down here may be on a later
/// proposal by now, sent or agreed, and that one keeps it.
fn theirs(c: &Connection, p: &Proposal) -> Res<Vec<Id>> {
    let all: Vec<Id> = p.lines.iter().filter_map(|l| l.item_id.clone()).collect();
    let elsewhere = c.prepare_cached(
        "SELECT l.item_id FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id WHERE l.item_id IN rarray(?) AND p.id <> ?
         AND (p.status = 'sent' OR p.status IN ('signed', 'paid') AND l.decision = 'approved')",
    )?.query_map((list(&all), &p.id), |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
    Ok(all.into_iter().filter(|id| !elsewhere.contains(id)).collect())
}

fn withdraw(c: &Transaction, p: &Proposal, by: By) -> Res<()> {
    let items = theirs(c, p)?;
    let cleared: Option<String> = c.query_row("SELECT name FROM items WHERE cleared IS NOT NULL AND id IN rarray(?) LIMIT 1", [list(&items)], |r| r.get(0)).optional()?;
    if let Some(name) = cleared {
        return Err(Fail::conflict(format!("{name} is already cleared to order, so this has to stand. Make a new proposal for what's different.")));
    }
    c.execute("UPDATE proposals SET status = 'replaced' WHERE id = ?", [&p.id])?;
    c.execute("UPDATE items SET client = 'none', client_note = '', agreed_price = NULL WHERE id IN rarray(?)", [list(&items)])?;
    log(c, Some(&p.project_id), by, &format!("took back proposal {} to change it", p.version), target(&p.id), false)
}

/// Records money for a signed proposal.
pub fn pay(c: &Transaction, id: &Id, b: PaymentIn, by: By) -> Res<()> {
    let p = load(c, id)?;
    if !matches!(p.status, ProposalStatus::Signed | ProposalStatus::Paid) {
        return Err(Fail::conflict("The client signs first. Then their payment can be recorded."));
    }
    record(c, &p.project_id, "proposal", id, p.total, b)?;
    log(c, Some(&p.project_id), by, &format!("recorded a payment for proposal {}", p.version), target(id), false)?;
    settle(c, id)
}

/// Fully paid, so what was approved can be ordered. A part payment changes nothing.
fn settle(c: &Transaction, id: &Id) -> Res<()> {
    let p = load(c, id)?;
    if p.status != ProposalStatus::Signed || p.received < p.total {
        return Ok(());
    }
    let items = approved(&p);
    c.execute("UPDATE proposals SET status = 'paid', paid = ? WHERE id = ?", (now().0, id))?;
    c.execute("UPDATE items SET client = 'paid' WHERE id IN rarray(?)", [list(&items)])?;
    clear_to_order(c, &items)
}

fn approved(p: &Proposal) -> Vec<Id> {
    p.lines.iter().filter(|l| l.decision == Decision::Approved).filter_map(|l| l.item_id.clone()).collect()
}

/// After a payment was removed. If the rest doesn't cover the total, its items wait for the money
/// again, which is only possible while none of them is on a PO.
pub fn unsettle(c: &Transaction, id: &Id) -> Res<()> {
    let p = load(c, id)?;
    if p.status != ProposalStatus::Paid || p.received >= p.total {
        return Ok(());
    }
    let items = list(&approved(&p));
    let on_po: bool = c.query_row("SELECT EXISTS (SELECT 1 FROM components WHERE po_id IS NOT NULL AND item_id IN rarray(?))", [&items], |r| r.get(0))?;
    if on_po {
        return Err(Fail::conflict("What this paid for is already on a purchase order. Cancel or delete that order first."));
    }
    c.execute("UPDATE proposals SET status = 'signed', paid = NULL WHERE id = ?", [id])?;
    c.execute("UPDATE items SET client = 'approved', cleared = NULL WHERE id IN rarray(?)", [&items])?;
    c.execute("UPDATE components SET column_id = NULL WHERE item_id IN rarray(?)", [&items])?;
    Ok(())
}
