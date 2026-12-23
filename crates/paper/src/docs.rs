//! The four documents. Their inputs are the shapes people outside the studio already see, so a
//! proposal, an invoice or a schedule has nowhere to put a cost.
use crate::press::{Pictures, Stuck, print};
use crate::show::{long_day, money, qty};
use coord_core::types::*;
use serde::Serialize;

/// The studio, as its letterhead.
pub struct Head { pub studio: String, pub address: String }
/// Who a document is for.
pub struct To { pub client: String, pub project: String }

/// Every template starts with these.
#[derive(Serialize)]
struct Top { title: String, studio: String, address: String, kind: String, number: String, foot: String, day: String }

impl Top {
    fn new(head: &Head, kind: &str, number: &str, day: &str) -> Self {
        let name = if number.is_empty() { kind.to_string() } else { format!("{kind}, {number}") };
        Self { title: format!("{name}, {}", head.studio), studio: head.studio.clone(), address: head.address.clone(), kind: kind.into(), number: number.into(), foot: format!("{}  ·  {name}", head.studio), day: long_day(day) }
    }
}

#[derive(Serialize)]
struct Order<'a> { #[serde(flatten)] top: Top, vendor: &'a str, ship_to: &'a str, vendor_ref: &'a str, notes: &'a str, lines: Vec<OrderRow>, total: String }
#[derive(Serialize)]
struct OrderRow { name: String, note: &'static str, qty: String, price: String, amount: String }

pub fn purchase_order(head: &Head, vendor: &str, day: &str, po: &VendorPo) -> Result<Vec<u8>, Stuck> {
    let line = |l: &VendorPoLine| {
        let each = l.unit.is_empty() || l.unit == "ea";
        let with = |text: String, join: &str| if each { text } else { format!("{text}{join}{}", l.unit) };
        let note = if l.cfa == CfaStatus::Off { "" } else { "Send a cutting for approval before you cut or ship." };
        OrderRow { name: l.name.clone(), note, qty: with(qty(l.qty), " "), price: with(money(l.unit_cost), " / "), amount: money(l.amount) }
    };
    let lines = po.lines.iter().map(line).collect();
    let top = Top::new(head, "Purchase order", &po.code, day);
    print(include_str!("typ/po.typ"), &Order { top, vendor, ship_to: &po.ship_to, vendor_ref: &po.vendor_ref, notes: &po.notes, lines, total: money(po.total) }, vec![], true)
}

#[derive(Serialize)]
struct Offer<'a> { #[serde(flatten)] top: Top, client: &'a str, project: &'a str, note: &'a str, rooms: Vec<OfferRoom<'a>>, sums: Vec<(&'static str, String)>, total: String, freight: bool, signed_by: &'a str, signed_day: String }
#[derive(Serialize)]
struct OfferRoom<'a> { name: &'a str, lines: Vec<OfferRow<'a>> }
#[derive(Serialize)]
struct OfferRow<'a> { name: &'a str, detail: String, price: String, freight: String, color: &'a str, picture: Option<usize> }

/// `signed_day` is the day it was signed where the studio is.
pub fn proposal(head: &Head, to: &To, day: &str, signed_day: &str, p: &PortalProposal, pictures: Pictures) -> Result<Vec<u8>, Stuck> {
    let (names, files) = numbered(pictures);
    let mut rooms: Vec<OfferRoom> = vec![];
    for l in &p.lines {
        let count = (l.qty > 1).then(|| format!("Quantity {}", l.qty));
        let detail = count.into_iter().chain((!l.detail.is_empty()).then(|| l.detail.clone())).collect::<Vec<_>>().join("\n");
        let freight = if l.freight.0 == 0 { String::new() } else { format!("+ {} freight", money(l.freight)) };
        let row = OfferRow { name: &l.name, detail, price: money(l.price), freight, color: &l.color, picture: find(&names, l.image.as_ref()) };
        match rooms.iter_mut().find(|r| r.name == l.room) {
            Some(room) => room.lines.push(row),
            None => rooms.push(OfferRoom { name: &l.room, lines: vec![row] }),
        }
    }
    let sums = [("Items", p.subtotal), ("Estimated freight", p.freight), ("Sales tax", p.tax)];
    let sums = sums.into_iter().filter(|(_, c)| c.0 != 0).map(|(l, c)| (l, money(c))).collect();
    let offer = Offer {
        top: Top::new(head, &format!("Proposal {}", p.version), "", day), client: &to.client, project: &to.project, note: &p.note, rooms, sums, total: money(p.total),
        freight: p.freight.0 != 0, signed_by: &p.signed_by, signed_day: long_day(signed_day),
    };
    print(include_str!("typ/proposal.typ"), &offer, files, true)
}

#[derive(Serialize)]
struct Bill<'a> { #[serde(flatten)] top: Top, client: &'a str, project: &'a str, lines: Vec<BillRow<'a>>, sums: Vec<(&'static str, String)>, due: (&'static str, String), refund: String, refund_why: String, pay: &'a str }
#[derive(Serialize)]
struct BillRow<'a> { text: &'a str, detail: &'a str, amount: String }

/// `upfront_name` is the studio's word for the first payment.
pub fn invoice(head: &Head, to: &To, day: &str, upfront_name: &str, pay: &str, inv: &Invoice) -> Result<Vec<u8>, Stuck> {
    let left = inv.total - inv.received;
    let sums = if inv.received.0 == 0 { vec![] } else { vec![("Total", money(inv.total)), ("Received", money(-inv.received))] };
    let due = if left.0 < 0 { ("Credit to you", money(-left)) } else if inv.received.0 > 0 { ("Balance due", money(left)) } else { ("Total due", money(left)) };
    let bill = Bill {
        top: Top::new(head, &format!("Invoice {}", inv.number), "", day), client: &to.client, project: &to.project,
        lines: inv.lines.iter().map(|l| BillRow { text: &l.text, detail: &l.detail, amount: money(l.amount) }).collect(), sums, due,
        refund: if inv.refund.0 > 0 { money(inv.refund) } else { String::new() }, refund_why: format!("What is left of your {} after this final invoice.", upfront_name.to_lowercase()),
        pay: if left.0 > 0 { pay } else { "" },
    };
    print(include_str!("typ/invoice.typ"), &bill, vec![], true)
}

#[derive(Serialize)]
struct Plan<'a> { #[serde(flatten)] top: Top, project: &'a str, note: &'a str, columns: Vec<PlanColumn>, rows: Vec<PlanRow>, changes: Vec<PlanChange<'a>>, changes_title: String }
#[derive(Serialize)]
struct PlanColumn { key: &'static str, label: &'static str, share: u8 }
#[derive(Serialize)]
struct PlanRow { cells: Vec<String>, changed: String, picture: Option<usize>, color: &'static str }
#[derive(Serialize)]
struct PlanChange<'a> { tag: &'a str, what: String, reason: &'a str, day: String }

pub fn schedule(head: &Head, project: &str, day: &str, s: &TradeSchedule, pictures: Pictures) -> Result<Vec<u8>, Stuck> {
    let (names, files) = numbered(pictures);
    let first = s.revision.number <= 1;
    let changes: &[RowChange] = if first { &[] } else { &s.revision.changes };
    // A column nobody filled in gives its room to the others.
    let columns: Vec<_> = s.kind.table().filter(|(key, ..)| matches!(*key, "tag" | "name") || s.rows.iter().any(|r| !r.cell(key).is_empty())).map(|(key, label, share)| PlanColumn { key, label, share }).collect();
    let rows = s.rows.iter().map(|r| {
        let changed = changes.iter().filter(|c| c.row_id == r.id).map(|c| c.what.clone()).collect::<Vec<_>>().join(", ");
        let picture = find(&names, r.image.as_ref());
        PlanRow { cells: columns.iter().map(|c| r.cell(c.key)).collect(), changed, picture, color: "#ffffff" }
    }).collect();
    let kind = if s.name.to_lowercase().ends_with("schedule") { s.name.clone() } else { format!("{} schedule", s.name) };
    let number = if s.revision.number == 0 { "Draft, not issued".into() } else { format!("Revision {}", s.revision.number) };
    let plan = Plan {
        top: Top::new(head, &kind, &number, day), project, note: &s.revision.note, rows, columns,
        changes: changes.iter().map(|c| PlanChange { tag: &c.tag, what: format!("{}: {}", c.name, c.what), reason: &c.reason, day: c.day.as_deref().map(long_day).unwrap_or_default() }).collect(),
        changes_title: format!("What changed since revision {}", s.revision.number.saturating_sub(1)),
    };
    print(include_str!("typ/schedule.typ"), &plan, files, true)
}

/// Splits pictures into their ids and their bytes, in the same order.
fn numbered(pictures: Pictures) -> (Vec<Id>, Vec<Vec<u8>>) {
    pictures.into_iter().unzip()
}
fn find(names: &[Id], id: Option<&Id>) -> Option<usize> {
    names.iter().position(|n| Some(n) == id)
}
