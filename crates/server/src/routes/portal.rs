//! The client's one page: what to sign, what to decide, what they owe and how things are coming along.
//! Nothing here has a cost, a markup or a vendor's name.
use crate::app::hash_token;
use crate::db::now;
use crate::error::{Fail, Res};
use crate::model::{Pick, View, items, word};
use crate::routes::proposals::{load_rated, totals};
use crate::routes::revisions::json;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension};
use std::collections::{BTreeMap, HashMap};

/// The first look at a proposal, so the studio knows it was seen.
pub fn unopened(c: &Connection, project: &Id) -> Res<bool> {
    Ok(c.prepare_cached("SELECT EXISTS (SELECT 1 FROM proposals WHERE project_id = ? AND status = 'sent' AND opened IS NULL)")?.query_row([project], |r| r.get(0))?)
}
pub fn mark_opened(c: &Connection, project: &Id) -> Res<()> {
    c.prepare_cached("UPDATE proposals SET opened = ? WHERE project_id = ? AND status = 'sent' AND opened IS NULL")?.execute((now().0, project))?;
    Ok(())
}

pub fn home(c: &Connection, project: &Id) -> Res<PortalHome> {
    let studio = c.prepare_cached("SELECT name, pay_instructions FROM studio")?.query_row([], |r| Ok(PortalStudio { name: r.get(0)?, pay_instructions: r.get(1)? }))?;
    let (project_name, client_name, color, install_date, house) = c.prepare_cached("SELECT name, client_name, color, install_date, house FROM projects WHERE id = ?")?
        .query_row([project], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, word(r, "house")?)))?;
    Ok(PortalHome {
        studio, project_name, client_name, color, house, contract: contract(c, project)?, proposals: proposals(c, project)?,
        items: progress(c, project)?, invoices: invoices(c, project)?, install_date,
    })
}

/// The contract as it was when it was sent.
#[derive(serde::Deserialize)]
struct Snapshot { file: Id, #[serde(default)] fields: Vec<ContractField>, #[serde(default)] values: BTreeMap<String, String> }

fn contract(c: &Connection, project: &Id) -> Res<Option<PortalContract>> {
    let found = c.prepare_cached(
        "SELECT p.contract_snapshot, p.contract_signed_file, p.contract_signed, p.contract_signed_by, p.upfront, p.upfront_waived OR s.billing = 'plain' AS none, p.upfront_paid, s.upfront_name
         FROM projects p JOIN studio s WHERE p.id = ? AND p.contract_status IN ('sent', 'signed')",
    )?.query_row([project], |r| {
        let sent: Option<String> = r.get("contract_snapshot")?;
        let words = sent.clone().unwrap_or_default();
        // Signed on paper: only the signed copy to show.
        let shown = match sent {
            Some(_) => Some(json::<Snapshot>(r, "contract_snapshot")?),
            None => r.get::<_, Option<Id>>("contract_signed_file")?.map(|file| Snapshot { file, fields: vec![], values: BTreeMap::new() }),
        };
        let none: bool = r.get("none")?;
        let upfront = if none { Cents(0) } else { Cents(r.get("upfront")?) };
        let stamp = hash_token(&format!("{} {words}", upfront.0));
        let paid = r.get::<_, Option<i64>>("upfront_paid")?.is_some() || upfront == Cents(0);
        let (signed, signed_by, upfront_name) = (r.get::<_, Option<i64>>("contract_signed")?.map(At), r.get("contract_signed_by")?, r.get("upfront_name")?);
        Ok(shown.map(|s| PortalContract { file: s.file, fields: s.fields, values: s.values, signed, signed_by, upfront_name, upfront, upfront_paid: paid, stamp }))
    }).optional()?;
    Ok(found.flatten())
}

fn proposals(c: &Connection, project: &Id) -> Res<Vec<PortalProposal>> {
    let ids = c.prepare_cached("SELECT id FROM proposals WHERE project_id = ? AND status IN ('sent', 'signed', 'paid')")?.query_map([project], |r| r.get(0))?.collect::<Result<Vec<Id>, _>>()?;
    Ok(load_rated(c, &ids)?.into_iter().map(|(p, rate)| {
        let sum = totals(p.lines.iter().filter(|l| l.decision == Decision::Approved), rate);
        let stamp = stamp(&p, sum.total);
        let lines = p.lines.into_iter().map(|l| PortalProposalLine {
            id: l.id, room: l.room, name: l.name, detail: l.detail, qty: l.qty, color: l.color, image: l.image, price: l.price, freight: l.freight, decision: l.decision, comment: l.comment,
        }).collect();
        PortalProposal { id: p.id, version: p.version, status: p.status, note: p.note, lines, subtotal: sum.subtotal, freight: sum.freight, tax: sum.tax, total: sum.total, received: p.received, signed: p.signed, signed_by: p.signed_by, stamp }
    }).collect())
}

/// The answers and the total, as one word to compare.
fn stamp(p: &Proposal, total: Cents) -> String {
    hash_token(&p.lines.iter().map(|l| format!("{} {};", l.id, l.decision.as_str())).chain([total.0.to_string()]).collect::<String>())
}

/// Two people can hold the same link, and the studio can send again while a page is open.
pub fn still(seen: Option<&str>, now: &str) -> Res<()> {
    if seen.is_none_or(|s| s == now) { Ok(()) } else { Err(Fail::conflict("This changed while you had it open. Have another look, then sign.")) }
}
pub fn proposal_stamp(p: &Proposal, rate: Ppm) -> String {
    stamp(p, totals(p.lines.iter().filter(|l| l.decision == Decision::Approved), rate).total)
}

/// Only what the client has been asked about, or has paid for.
fn progress(c: &Connection, project: &Id) -> Res<Vec<PortalItem>> {
    let mut q = c.prepare_cached("SELECT id, name FROM rooms WHERE project_id = ?")?;
    let rooms = q.query_map([project], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<HashMap<Id, String>, _>>()?;
    Ok(items(c, Pick::Project(project), View::NoCosts)?.into_iter().filter_map(|i| {
        // A broken one is on its way back to being ordered, not waiting for install day.
        let step = if i.flag.as_deref() == Some("Damaged") { PortalStep::Ordered } else { step(i.journey, i.client)? };
        let coming = matches!(step, PortalStep::Ordered | PortalStep::Making | PortalStep::OnItsWay);
        let eta = i.components.iter().filter(|k| k.stage < Some(OrderStage::Received)).filter_map(|k| k.eta.clone()).max().filter(|_| coming);
        Some(PortalItem { room: rooms.get(&i.room_id).cloned().unwrap_or_default(), name: i.name, qty: i.qty, color: i.color, image: i.image, step, eta })
    }).collect())
}

fn step(journey: Journey, client: ClientState) -> Option<PortalStep> {
    match journey {
        Journey::Specified => None,
        Journey::Proposed => Some(PortalStep::Choosing),
        Journey::Approved | Journey::Paid if client == ClientState::Declined => None,
        Journey::Approved | Journey::Paid => Some(PortalStep::Approved),
        Journey::Ordered | Journey::Acknowledged => Some(PortalStep::Ordered),
        Journey::Making => Some(PortalStep::Making),
        Journey::Shipped => Some(PortalStep::OnItsWay),
        Journey::Received => Some(PortalStep::Arrived),
        Journey::Installed => Some(PortalStep::Installed),
    }
}

fn invoices(c: &Connection, project: &Id) -> Res<Vec<PortalInvoice>> {
    let mut lines: HashMap<Id, Vec<InvoiceLine>> = HashMap::new();
    let mut q = c.prepare_cached("SELECT l.* FROM invoices v JOIN invoice_lines l ON l.invoice_id = v.id WHERE v.project_id = ? AND v.status IN ('sent', 'paid') ORDER BY l.invoice_id, l.position")?;
    for found in q.query_map([project], |r| Ok((r.get::<_, Id>("invoice_id")?, InvoiceLine { kind: word(r, "kind")?, text: r.get("text")?, detail: r.get("detail")?, amount: Cents(r.get("amount")?) })))? {
        let (invoice, line) = found?;
        lines.entry(invoice).or_default().push(line);
    }
    let mut q = c.prepare_cached(
        "SELECT v.*, (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = v.id) AS received
         FROM invoices v WHERE project_id = ? AND status IN ('sent', 'paid') ORDER BY number DESC",
    )?;
    let rows = q.query_map([project], |r| {
        let id: Id = r.get("id")?;
        let lines = lines.remove(&id).unwrap_or_default();
        Ok(PortalInvoice { id, number: r.get("number")?, status: word(r, "status")?, total: lines.iter().map(|l| l.amount).sum(), received: Cents(r.get("received")?), lines, sent: r.get::<_, Option<i64>>("sent")?.map(At) })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Marks the contract signed. What that starts is the onboarding's business.
pub fn sign_contract(c: &Connection, project: &Id, name: &str, seen: Option<&str>) -> Res<()> {
    if let Some(k) = contract(c, project)? {
        still(seen, &k.stamp)?;
    }
    let n = c.execute("UPDATE projects SET contract_status = 'signed', contract_signed = ?, contract_signed_by = ? WHERE id = ? AND contract_status = 'sent'", (now().0, name, project))?;
    if n == 0 { Err(Fail::conflict("There's no contract waiting to be signed.")) } else { Ok(()) }
}
