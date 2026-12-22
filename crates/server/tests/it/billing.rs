//! docs/money-policy.md, section 5, as written. The numbers in these tests are the policy's own.
use crate::desk::Desk;
use crate::world::Reply;
use coord::db::{Db, new_id};
use coord::routes::invoices;
use coord_core::types::*;
use proptest::prelude::*;
use serde_json::json;

async fn draft(d: &Desk, is_final: bool) -> Reply {
    d.sam.post("/api/projects/hill/invoices", json!({ "is_final": is_final })).await
}
async fn send(d: &Desk, inv: &Invoice) -> Invoice {
    let sent = d.sam.post(&format!("/api/invoices/{}/send", inv.id), json!({})).await.is(200).json();
    assert!(sent["link"]["url"].as_str().unwrap().contains("/open#"));
    serde_json::from_value(sent["invoice"].clone()).unwrap()
}
fn amounts(inv: &Invoice) -> Vec<(InvoiceLineKind, i64)> {
    inv.lines.iter().map(|l| (l.kind, l.amount.0)).collect()
}

const FREIGHT_OVER: &str = "UPDATE items SET freight_actual = 84500, freight_decision = 'bill' WHERE id = 'sofa'";

#[tokio::test]
async fn prepaid_35_hours_with_a_freight_adjustment_is_795() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    d.sql(FREIGHT_OVER).await;
    let inv: Invoice = draft(&d, false).await.ok();
    assert_eq!(amounts(&inv), [(InvoiceLineKind::Time, 525_000), (InvoiceLineKind::Upfront, -450_000), (InvoiceLineKind::Freight, 4_500)]);
    assert_eq!((inv.total, inv.refund), (Cents(79_500), Cents(0)));
    assert_eq!(inv.lines[0].detail, "35 h × $150.00");
    assert_eq!(inv.lines[2].text, "Freight adjustment: Tight-back sofa, 96 in");
}

#[tokio::test]
async fn prepaid_5250_of_time_less_4500_is_750() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    assert_eq!(draft(&d, false).await.ok::<Invoice>().total, Cents(75_000));
}

#[tokio::test]
async fn prepaid_20_hours_then_closing_refunds_1500() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(20.0).await;
    let inv: Invoice = draft(&d, true).await.ok();
    assert_eq!((inv.total, inv.refund), (Cents(0), Cents(150_000)));
    let sent = send(&d, &inv).await;
    assert_eq!(sent.status, InvoiceStatus::Paid, "nothing is due, so nothing waits");
}

#[tokio::test]
async fn held_comes_off_the_final_invoice_only() {
    let d = Desk::new().await;
    d.sql("UPDATE studio SET billing = 'held'").await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    let first: Invoice = draft(&d, false).await.ok();
    assert_eq!(amounts(&first), [(InvoiceLineKind::Time, 525_000)]);
    send(&d, &first).await;

    // $4,500.00 held, $1,000.00 of final time: $0.00 due, $3,500.00 to refund.
    d.sql("UPDATE projects SET rate = 10000").await;
    d.hours(10.0).await;
    let last: Invoice = draft(&d, true).await.ok();
    assert_eq!((last.total, last.refund), (Cents(0), Cents(350_000)));
}

#[tokio::test]
async fn a_flat_fee_bills_the_parts_that_are_done_and_never_hours() {
    let d = Desk::new().await;
    d.sql("UPDATE studio SET billing = 'flat'").await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    draft(&d, false).await.is(409);
    d.sam.post("/api/projects/hill/milestones", json!({"name": "Concept", "amount": 600_000})).await.is(200);
    let parts: Vec<Milestone> = d.sam.post("/api/projects/hill/milestones", json!({"name": "Drawings", "amount": 900_000})).await.ok();
    d.sam.patch(&format!("/api/milestones/{}", parts[0].id), json!({"done": true})).await.is(200);
    let inv: Invoice = draft(&d, true).await.ok();
    assert_eq!(amounts(&inv), [(InvoiceLineKind::Milestone, 600_000)], "the first payment is a part of the fee, so it isn't taken off or given back");
    assert_eq!((inv.total, inv.refund), (Cents(600_000), Cents(0)));
    assert_eq!(d.one::<i64>("SELECT COUNT(*) FROM time_entries WHERE invoice_id IS NOT NULL").await, 0);

    let on_invoice = format!("/api/milestones/{}", parts[0].id);
    d.sam.patch(&on_invoice, json!({"amount": 1})).await.is(409);
    d.sam.delete(&on_invoice).await.is(409);
    d.sam.delete(&format!("/api/milestones/{}", parts[1].id)).await.is(200);
    d.sam.post("/api/projects/hill/milestones", json!({"name": "Free", "amount": 0})).await.is(422);
}

#[tokio::test]
async fn with_no_first_payment_every_billable_hour_is_invoiced() {
    let d = Desk::new().await;
    d.sql("UPDATE studio SET billing = 'plain'").await;
    d.hours(7.5).await;
    let inv: Invoice = draft(&d, false).await.ok();
    assert_eq!((inv.lines[0].text.as_str(), inv.lines[0].detail.as_str()), ("Design time, Sam Rivera", "7.5 h × $150.00"));
    assert_eq!(inv.total, Cents(112_500));
}

#[tokio::test]
async fn time_is_grouped_by_person_and_rounded_once() {
    let d = Desk::new().await;
    d.w.teammate(&d.sam, "lee@example.com", false).await;
    d.sql("UPDATE studio SET billing = 'plain'; UPDATE projects SET rate = 10001;
           INSERT INTO time_entries (id, project_id, person_id, task, day, time, billed, billable)
             SELECT 't' || n.value || w.rowid, 'hill', w.id, 'Design', date('now'), 1200, 1200, n.value < 3 FROM people w, json_each('[0,1,2,3]') n;").await;
    let inv: Invoice = draft(&d, false).await.ok();
    // Three 20 minute entries are one hour. Rounding each would give $100.02.
    assert_eq!(amounts(&inv), [(InvoiceLineKind::Time, 10_001), (InvoiceLineKind::Time, 10_001)]);
    assert_eq!(inv.lines[1].text, "Design time, Lee Okafor");
    assert_eq!(d.one::<i64>("SELECT COUNT(*) FROM time_entries WHERE invoice_id IS NULL").await, 2, "time that isn't billable never reaches an invoice");
}

#[tokio::test]
async fn freight_is_a_charge_a_credit_or_absorbed_and_comes_off_nothing() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    // The client signed for $800.00. What the item says now doesn't matter.
    d.sql("INSERT INTO proposals (id, project_id, version, status, signed) VALUES ('p1', 'hill', 1, 'paid', 1);
           INSERT INTO proposal_lines (id, proposal_id, item_id, position, freight, decision) VALUES ('l1', 'p1', 'sofa', 0, 80000, 'approved');
           UPDATE items SET freight = 99900, freight_actual = 77000 WHERE id = 'sofa'").await;
    draft(&d, false).await.is(409);
    d.sql("UPDATE items SET freight_decision = 'absorb'").await;
    draft(&d, false).await.is(409);
    d.sql("UPDATE items SET freight_decision = 'bill'").await;
    let inv: Invoice = draft(&d, false).await.ok();
    assert_eq!(amounts(&inv), [(InvoiceLineKind::Freight, -3_000)]);
    assert_eq!(send(&d, &inv).await.status, InvoiceStatus::Paid, "a credit asks for nothing");
    draft(&d, false).await.is(409);
}

#[tokio::test]
async fn deleting_a_draft_lets_go_of_everything_it_gathered() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    d.sql(FREIGHT_OVER).await;
    let first: Invoice = draft(&d, false).await.ok();
    draft(&d, false).await.is(409);
    d.sam.delete(&format!("/api/invoices/{}", first.id)).await.is(204);
    let again: Invoice = draft(&d, false).await.ok();
    assert_eq!((again.number, again.total, amounts(&again)), (first.number, first.total, amounts(&first)));
    send(&d, &again).await;
    d.sam.delete(&format!("/api/invoices/{}", again.id)).await.is(409);
    d.sam.post(&format!("/api/invoices/{}/send", again.id), json!({})).await.is(409);
    let all: Vec<Invoice> = d.sam.get("/api/projects/hill/invoices").await.ok();
    assert_eq!(all.len(), 1);
}

#[tokio::test]
async fn an_invoice_is_paid_once_everything_is_in_and_extra_shows_as_credit() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    let inv: Invoice = draft(&d, false).await.ok();
    let pay = format!("/api/invoices/{}/payments", inv.id);
    d.sam.post(&pay, json!({"note": "Check 1042"})).await.is(409);
    send(&d, &inv).await;
    let part: Invoice = d.sam.post(&pay, json!({"amount": 50_000, "note": "Check 1042"})).await.ok();
    assert_eq!((part.status, part.received, part.total), (InvoiceStatus::Sent, Cents(50_000), Cents(75_000)));
    let full: Invoice = d.sam.post(&pay, json!({"note": "Check 1043"})).await.ok();
    assert_eq!((full.status, full.received, full.payments.len()), (InvoiceStatus::Paid, Cents(75_000), 2));
    let extra: Invoice = d.sam.post(&pay, json!({"amount": 1, "note": "Rounding"})).await.ok();
    assert_eq!((extra.status, extra.received), (InvoiceStatus::Paid, Cents(75_001)));
    // Taking a record back leaves the balance due again.
    d.sam.delete(&format!("/api/payments/{}", full.payments[1].id)).await.is(204);
    let back: Vec<Invoice> = d.sam.get("/api/projects/hill/invoices").await.ok();
    assert_eq!((back[0].status, back[0].received), (InvoiceStatus::Sent, Cents(50_001)));
}

#[tokio::test]
async fn an_invoice_needs_a_started_project_and_a_rate() {
    let d = Desk::new().await;
    d.hours(1.0).await;
    d.sql("UPDATE projects SET rate = NULL").await;
    draft(&d, false).await.is(409);
    d.sql("UPDATE projects SET rate = 15000, status = 'pending'").await;
    draft(&d, false).await.is(409);
    d.sam.get("/api/projects/nothing/invoices").await.is(404);
}

/// What the studio does between invoices.
#[derive(Debug, Clone)]
enum Step { Hours(i64), Paid(i64), Freight(i64), Invoice }

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![(1i64..200_000).prop_map(Step::Hours), (1i64..2_000_000).prop_map(Step::Paid), (0i64..200_000).prop_map(Step::Freight), Just(Step::Invoice)]
}

fn apply(db: &Db, p: &str, step: &Step) {
    db.write_now(|c| {
        match step {
            Step::Hours(secs) => { c.execute("INSERT INTO time_entries (id, project_id, person_id, task, day, time, billed) VALUES (?1, ?2, 'sam', '', '', ?3, ?3)", (new_id(), p, secs))?; }
            Step::Paid(cents) => { c.execute("INSERT INTO payments (id, project_id, kind, target_id, amount, note, day) VALUES (?1, ?2, 'upfront', ?2, ?3, '', '')", (new_id(), p, cents))?; }
            Step::Freight(actual) => { c.execute("INSERT INTO items (id, project_id, room_id, name, color, markup, freight, freight_actual, freight_decision, position, created) VALUES (?1, ?2, ?2, 'Rug', '', 0, 80000, ?3, 'bill', 0, 0)", (new_id(), p, actual))?; }
            Step::Invoice => finish(c, p, false),
        }
        Ok(())
    }).unwrap();
}
/// Drafts and sends. "Nothing to bill" is a fine answer.
fn finish(c: &rusqlite::Transaction, p: &str, is_final: bool) {
    if let Ok(id) = invoices::draft(c, &p.to_owned(), is_final) {
        c.execute("UPDATE invoices SET status = 'sent' WHERE id = ?", [id]).unwrap();
    }
}

#[test]
fn whatever_happens_the_first_payment_is_used_or_returned_to_the_cent() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::studio(&dir.path().join("studio.db")).unwrap();
    db.write_now(|c| {
        coord::routes::auth::start_studio(c, "Example", "UTC")?;
        coord::routes::auth::add_person(c, "sam", "Sam", "", true, true)
    }).unwrap();
    let steps = proptest::collection::vec(step(), 1..14);
    proptest!(ProptestConfig::with_cases(150), |(steps in steps, rate in 1i64..60_000, mode in prop_oneof![Just("prepaid"), Just("held"), Just("plain")])| {
        let p = new_id();
        db.write_now(|c| {
            c.execute("UPDATE studio SET billing = ?", [mode])?;
            c.execute("INSERT INTO projects (id, name, code, color, client_name, status, rate, created) VALUES (?1, 'P', ?1, '', 'C', 'active', ?2, 0)", (&p, rate))?;
            Ok(c.execute("INSERT INTO rooms (id, project_id, name, position) VALUES (?1, ?1, 'R', 0)", [&p])?)
        }).unwrap();
        for s in &steps { apply(&db, &p, s); }
        db.write_now(|c| { finish(c, &p, true); Ok(()) }).unwrap();

        db.write_now(|c| {
            let one = |sql: &str| c.query_row(sql, [&p], |r| r.get::<_, i64>(0)).unwrap();
            let all = invoices::for_project(c, &p)?;
            let received = one("SELECT COALESCE(SUM(amount), 0) FROM payments WHERE project_id = ? AND kind = 'upfront'");
            let used = one("SELECT COALESCE(SUM(upfront_used), 0) FROM invoices WHERE project_id = ?");
            let refunded: i64 = all.iter().map(|i| i.refund.0).sum();
            assert_eq!(used + refunded, received);
            assert_eq!(one("SELECT COUNT(*) FROM time_entries WHERE project_id = ? AND invoice_id IS NULL"), 0, "every hour was billed");
            for inv in &all {
                let of = |k| inv.lines.iter().filter(|l| l.kind == k).map(|l| l.amount.0).sum::<i64>();
                assert_eq!(inv.total.0, inv.lines.iter().map(|l| l.amount.0).sum::<i64>());
                assert!(-of(InvoiceLineKind::Upfront) <= of(InvoiceLineKind::Time), "it only ever comes off time");
                assert!(inv.total.0 >= of(InvoiceLineKind::Freight), "never off freight");
            }
            Ok(())
        }).unwrap();
    });
}
