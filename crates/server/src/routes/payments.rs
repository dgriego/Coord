//! Money that arrived outside Coord, recorded by hand. A record is never edited, only removed and entered again.
use crate::access::Actor;
use crate::check;
use crate::db::{list, new_id, today};
use crate::error::{Fail, Res};
use crate::model::{By, log};
use crate::routes::signing;
use axum::extract::Path;
use axum::http::StatusCode;
use coord_core::money::MAX_CENTS;
use coord_core::types::*;
use rusqlite::{Connection, Transaction};
use std::collections::HashMap;

/// Records a payment and returns everything received so far. `due` is the document's whole total:
/// with no amount given, the payment is `due` less what already came in. `kind` is `upfront`,
/// `proposal` or `invoice`. The caller decides what being paid means.
pub fn record(c: &Transaction, project: &Id, kind: &str, target: &Id, due: Cents, p: PaymentIn) -> Res<Cents> {
    let before = received(c, target)?;
    let amount = match p.amount {
        Some(a) if a.0 <= 0 => return Err(Fail::field("amount", "Type the amount that came in.")),
        Some(a) => Cents(check::cents("amount", a)?),
        None if before >= due => return Err(Fail::conflict("Nothing is due here. To record extra money, type its amount.")),
        None => due - before,
    };
    let after = before + amount;
    if after.0 > MAX_CENTS {
        return Err(Fail::field("amount", "That number is out of range."));
    }
    let note = check::text("note", &p.note, 200)?;
    let day = match check::day("on", p.on.as_deref().unwrap_or_default())? {
        Some(day) => day,
        None => today(c)?,
    };
    // A second click, or a try again after the connection dropped, must not count the money twice.
    let again: bool = c.prepare_cached("SELECT EXISTS (SELECT 1 FROM payments WHERE target_id = ? AND amount = ? AND note = ? AND day = ?)")?
        .query_row((target, amount.0, &note, &day), |r| r.get(0))?;
    if again {
        return Err(Fail::conflict("This payment is already recorded. If a second one came in, add a note to tell them apart."));
    }
    c.prepare_cached("INSERT INTO payments (id, project_id, kind, target_id, amount, note, day) VALUES (?, ?, ?, ?, ?, ?, ?)")?
        .execute((new_id(), project, kind, target, amount.0, note, day))?;
    Ok(after)
}

fn received(c: &Connection, target: &Id) -> Res<Cents> {
    Ok(Cents(c.prepare_cached("SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = ?")?.query_row([target], |r| r.get(0))?))
}

pub fn payments_for(c: &Connection, target: &Id) -> Res<Vec<Payment>> {
    Ok(payments_by(c, std::slice::from_ref(target))?.remove(target).unwrap_or_default())
}

/// One query, however many documents. Oldest first.
pub fn payments_by(c: &Connection, targets: &[Id]) -> Res<HashMap<Id, Vec<Payment>>> {
    let mut q = c.prepare_cached("SELECT target_id, id, amount, note, day FROM payments WHERE target_id IN rarray(?) ORDER BY day, rowid")?;
    let rows = q.query_map([list(targets)], |r| {
        Ok((r.get::<_, Id>(0)?, Payment { id: r.get(1)?, amount: Cents(r.get(2)?), note: r.get(3)?, day: r.get(4)? }))
    })?;
    let mut out: HashMap<Id, Vec<Payment>> = HashMap::new();
    for row in rows {
        let (target, payment) = row?;
        out.entry(target).or_default().push(payment);
    }
    Ok(out)
}

pub async fn delete(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    let who = (actor.id, actor.name);
    actor.db.write(move |c| remove(c, &id, By::Person(&who.0, &who.1))).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Takes a record back. What it paid for becomes unpaid again if the rest doesn't cover it.
pub fn remove(c: &Transaction, id: &Id, by: By) -> Res<()> {
    let (project, kind, target): (Id, String, Id) =
        c.query_row("DELETE FROM payments WHERE id = ? RETURNING project_id, kind, target_id", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let left = received(c, &target)?;
    let place = match kind.as_str() {
        "proposal" => {
            signing::unsettle(c, &target)?;
            Some(format!("proposal:{target}"))
        }
        "invoice" => {
            c.execute(
                "UPDATE invoices SET status = 'sent', paid = NULL WHERE id = ?1 AND status = 'paid'
                 AND ?2 < (SELECT COALESCE(SUM(amount), 0) FROM invoice_lines WHERE invoice_id = ?1)",
                (&target, left.0),
            )?;
            Some(format!("invoice:{target}"))
        }
        _ => {
            unpay_first(c, &target, left)?;
            None
        }
    };
    log(c, Some(&project), by, "removed a payment", place, false)
}

/// Hours already invoiced were billed around the first payment, so it has to stay.
fn unpay_first(c: &Transaction, project: &Id, left: Cents) -> Res<()> {
    let used: bool = c.query_row(
        "SELECT EXISTS (SELECT 1 FROM time_entries WHERE project_id = ?1 AND invoice_id IS NOT NULL) OR EXISTS (SELECT 1 FROM invoices WHERE project_id = ?1 AND upfront_used > 0)",
        [project], |r| r.get(0),
    )?;
    if used {
        return Err(Fail::conflict("Hours have been invoiced around this payment, so it can't be removed."));
    }
    // Without it the project is waiting for its first payment again.
    c.execute(
        "UPDATE projects SET upfront_paid = NULL, status = CASE status WHEN 'active' THEN 'pending' ELSE status END
         WHERE id = ? AND upfront_paid IS NOT NULL AND NOT upfront_waived AND upfront > ?",
        (project, left.0),
    )?;
    Ok(())
}
