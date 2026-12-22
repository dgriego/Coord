//! What goes on an invoice, under each way a studio bills. The rules are docs/money-policy.md, section 5.
use crate::error::{Fail, Res};
use crate::model::word;
use coord_core::money::for_time;
use coord_core::types::*;
use coord_paper::show::{hours, money};
use rusqlite::{Connection, Transaction, named_params};

/// Freight the client agreed to. A signed proposal keeps its estimate, whatever happens to the item later.
/// Expects `i` (items).
pub const FREIGHT_AGREED: &str = "COALESCE((SELECT l.freight FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id
  WHERE l.item_id = i.id AND l.decision = 'approved' AND p.status IN ('signed', 'paid') ORDER BY p.signed DESC LIMIT 1), i.freight)";

/// An invoice about to be written.
pub struct Gathered { pub lines: Vec<InvoiceLine>, pub upfront_used: Cents, pub refund: Cents }

struct Terms { mode: BillingMode, upfront_name: String, rate: Option<Cents>, received: Cents, left: Cents }

/// How much of the first payment an invoice uses, and how much goes back to the client.
/// It only ever comes off time. `left` is what earlier invoices haven't used.
pub fn use_upfront(mode: BillingMode, is_final: bool, time: Cents, left: Cents) -> (Cents, Cents) {
    let used = match mode {
        // It was a part of the fee, so it is already spent.
        BillingMode::Flat => return (Cents(0), Cents(0)),
        BillingMode::Held if !is_final => Cents(0),
        // With no first payment there is nothing left. If the studio changed its way of billing
        // midway there may be, and the client's money is used rather than forgotten.
        BillingMode::Prepaid | BillingMode::Held | BillingMode::Plain => time.min(left),
    };
    (used, if is_final { left - used } else { Cents(0) })
}

pub fn gather(c: &Connection, project: &Id, is_final: bool) -> Res<Gathered> {
    let t = terms(c, project)?;
    let mut lines = if t.mode == BillingMode::Flat { fee(c, project)? } else { time(c, project, t.rate)? };
    let billed = lines.iter().filter(|l| l.kind == InvoiceLineKind::Time).map(|l| l.amount).sum();
    let (upfront_used, refund) = use_upfront(t.mode, is_final, billed, t.left);
    if upfront_used.0 > 0 {
        let after = t.left - upfront_used;
        let left = if after.0 == 0 { "all of it now used".into() } else { format!("{} left", money(after)) };
        lines.push(InvoiceLine { kind: InvoiceLineKind::Upfront, text: format!("{} applied", t.upfront_name), detail: format!("{} received, {left}", money(t.received)), amount: -upfront_used });
    }
    lines.extend(freight(c, project)?);
    if lines.is_empty() && refund.0 == 0 {
        return Err(Fail::conflict(match t.mode {
            BillingMode::Flat => "Nothing to bill yet. Mark a part of the fee as done first.",
            _ => "Nothing to bill yet. New hours will show up here as they're tracked.",
        }));
    }
    Ok(Gathered { lines, upfront_used, refund })
}

fn terms(c: &Connection, project: &Id) -> Res<Terms> {
    let (status, t): (ProjectStatus, Terms) = c.prepare_cached(
        "SELECT p.status, p.rate, s.billing, s.upfront_name,
           (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = p.id AND kind = 'upfront') AS received,
           (SELECT COALESCE(SUM(upfront_used + refund), 0) FROM invoices WHERE project_id = p.id) AS gone
         FROM projects p, studio s WHERE p.id = ?",
    )?.query_row([project], |r| {
        let received = Cents(r.get("received")?);
        let left = Cents(received.0 - r.get::<_, i64>("gone")?).max(Cents(0));
        Ok((word(r, "status")?, Terms { mode: word(r, "billing")?, upfront_name: r.get("upfront_name")?, rate: r.get::<_, Option<i64>>("rate")?.map(Cents), received, left }))
    })?;
    if status == ProjectStatus::Pending {
        return Err(Fail::conflict("This project starts once the contract is signed and the first payment is in or waived. Then it can be invoiced."));
    }
    Ok(t)
}

/// One line for each person, rounded once, so the amount matches the hours beside it.
fn time(c: &Connection, project: &Id, rate: Option<Cents>) -> Res<Vec<InvoiceLine>> {
    let mut q = c.prepare_cached(
        "SELECT w.name, SUM(t.billed) FROM time_entries t JOIN people w ON w.id = t.person_id
         WHERE t.project_id = ? AND t.billable AND t.invoice_id IS NULL GROUP BY w.id ORDER BY w.rowid",
    )?;
    let people = q.query_map([project], |r| Ok((r.get::<_, String>(0)?, Secs(r.get(1)?))))?.collect::<Result<Vec<_>, _>>()?;
    if people.is_empty() {
        return Ok(vec![]);
    }
    let rate = rate.ok_or_else(|| Fail::conflict("Set this project's hourly rate first. There are hours waiting to be billed."))?;
    let line = |(name, t)| InvoiceLine { kind: InvoiceLineKind::Time, text: format!("Design time, {name}"), detail: format!("{} × {}", hours(t), money(rate)), amount: for_time(rate, t) };
    Ok(people.into_iter().map(line).collect())
}

/// Parts of a flat fee that are done.
fn fee(c: &Connection, project: &Id) -> Res<Vec<InvoiceLine>> {
    let mut q = c.prepare_cached("SELECT name, amount FROM milestones WHERE project_id = ? AND done IS NOT NULL AND invoice_id IS NULL ORDER BY position")?;
    let rows = q.query_map([project], |r| Ok(InvoiceLine { kind: InvoiceLineKind::Milestone, text: r.get(0)?, detail: String::new(), amount: Cents(r.get(1)?) }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn freight(c: &Connection, project: &Id) -> Res<Vec<InvoiceLine>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT i.name, {FREIGHT_AGREED} AS agreed, i.freight_actual FROM items i
         WHERE i.project_id = ? AND i.freight_decision = 'bill' AND i.freight_actual IS NOT NULL AND i.freight_invoice IS NULL AND i.freight_actual <> agreed
         ORDER BY i.position, i.created"
    ))?;
    let rows = q.query_map([project], |r| {
        let (name, agreed, actual) = (r.get::<_, String>(0)?, Cents(r.get(1)?), Cents(r.get(2)?));
        Ok(InvoiceLine { kind: InvoiceLineKind::Freight, text: format!("Freight adjustment: {name}"), detail: format!("{} actual, {} estimated", money(actual), money(agreed)), amount: actual - agreed })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Marks what `gather` found as belonging to this invoice. Deleting a draft lets go of it again,
/// because every one of these columns is `ON DELETE SET NULL`.
pub fn claim(c: &Transaction, project: &Id, invoice: &Id) -> Res<()> {
    let params = named_params! { ":invoice": invoice, ":project": project };
    c.execute("UPDATE time_entries SET invoice_id = :invoice WHERE project_id = :project AND billable AND invoice_id IS NULL AND (SELECT billing FROM studio) <> 'flat'", params)?;
    c.execute("UPDATE milestones SET invoice_id = :invoice WHERE project_id = :project AND done IS NOT NULL AND invoice_id IS NULL AND (SELECT billing FROM studio) = 'flat'", params)?;
    c.execute(
        &format!("UPDATE items AS i SET freight_invoice = :invoice WHERE i.project_id = :project AND i.freight_decision = 'bill' AND i.freight_actual IS NOT NULL AND i.freight_invoice IS NULL AND i.freight_actual <> {FREIGHT_AGREED}"),
        params,
    )?;
    Ok(())
}
