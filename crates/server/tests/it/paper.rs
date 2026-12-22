use crate::desk::Desk;
use crate::onboarding::text;
use crate::world::{As, PNG};
use coord_core::types::*;
use serde_json::json;

/// The sofa on a signed proposal, an order for each half of it, an invoice and a schedule.
async fn full() -> Desk {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(35.0).await;
    d.sql("INSERT INTO proposals (id, project_id, version, status, note, tax, sent) VALUES ('prop', 'hill', 2, 'sent', 'Start with the *sofa*. #pagebreak()', 82500, unixepoch());
           INSERT INTO proposal_lines (id, proposal_id, item_id, position, room, name, detail, qty, color, price, freight) VALUES
             ('l1', 'prop', 'sofa', 0, 'Living room', 'Tight-back sofa, 96 in', 'Legs: walnut', 1, '#7b8b69', 1000000, 80000),
             ('l2', 'prop', NULL, 1, 'Living room', 'Mirror', '', 2, '#cccccc', 50000, 0);
           INSERT INTO pos (id, project_id, vendor_id, code, status, ship_to, created, sent) VALUES ('po', 'hill', 'linen', 'HILL-02', 'sent', 'Northside Upholstery', 1, unixepoch()), ('po2', 'hill', 'north', 'draft-po2', 'draft', '', 1, NULL);
           UPDATE components SET po_id = 'po', cfa = 'waiting' WHERE id = 'fabric';
           INSERT INTO schedules (id, project_id, name, prefix) VALUES ('light', 'hill', 'Lighting', 'L');
           INSERT INTO schedule_rows (id, schedule_id, position, tag, name, qty) VALUES ('r1', 'light', 1, 'L-1', 'Pendant', 3);").await;
    d
}
async fn read(who: &As, path: &str) -> String {
    let r = who.get(path).await.is(200);
    assert!(r.bytes.starts_with(b"%PDF-"));
    text(&r.bytes)
}
#[track_caller]
fn has(words: &str, wanted: &[&str]) {
    for w in wanted {
        assert!(words.contains(w), "{w} in {words}");
    }
}

#[tokio::test]
async fn a_purchase_order_shows_the_vendor_its_price_and_nothing_about_the_client() {
    let d = full().await;
    let words = read(&d.sam, "/api/pos/po/pdf").await;
    // 14 yards at $185.00.
    has(&words, &["HILL-02", "Linen & Loom", "14 yd", "$185.00 / yd", "$2,590.00", "Northside Upholstery"]);
    assert!(!words.contains("Hollis") && !words.contains("$231.25"), "{words}");
    has(&read(&d.sam, "/api/pos/po2/pdf").await, &["Draft"]);
}

#[tokio::test]
async fn a_proposal_adds_up_and_has_no_cost_in_it() {
    let d = full().await;
    let words = read(&d.sam, "/api/proposals/prop/pdf").await;
    // ($10,000 + $500 + $800) at 8.25% is $932.25.
    has(&words, &["The Hollis family", "$10,000.00", "$800.00", "$932.25", "$12,232.25", "Freight is estimated; actual freight will be billed.", "*sofa*", "#pagebreak()"]);
    for hidden in ["5,410", "2,590", "185.00", "Northside", "Linen & Loom", "arkup", "25%"] {
        assert!(!words.contains(hidden), "{hidden} in {words}");
    }
    // Signed with one no: the paper and its total cover what was approved.
    d.sql("UPDATE proposal_lines SET decision = iif(id = 'l1', 'approved', 'declined'); UPDATE proposals SET status = 'signed', signed = unixepoch(), signed_by = 'Dana Hollis'").await;
    let words = read(&d.sam, "/api/proposals/prop/pdf").await;
    has(&words, &["$891.00", "$11,691.00", "signed by Dana Hollis"]);
    assert!(!words.contains("Mirror"), "{words}");
}

#[tokio::test]
async fn an_invoice_says_what_the_screen_says() {
    let d = full().await;
    let inv: Invoice = d.sam.post("/api/projects/hill/invoices", json!({"is_final": false})).await.ok();
    let words = read(&d.sam, &format!("/api/invoices/{}/pdf", inv.id)).await;
    has(&words, &["Invoice 1", "35 h × $150.00", "$5,250.00", "−$4,500.00", "$750.00", "Checks to Example Studio"]);
}

#[tokio::test]
async fn a_schedule_prints_the_revision_asked_for() {
    let d = full().await;
    has(&read(&d.sam, "/api/schedules/light/pdf").await, &["Lighting schedule", "Draft, not issued", "L-1", "Pendant"]);
    d.sam.post("/api/schedules/light/issue", json!({"note": "First issue", "reasons": []})).await.is(200);
    d.sam.patch("/api/schedule-rows/r1", json!({"qty": 4})).await.is(200);
    let words = read(&d.sam, "/api/schedules/light/pdf").await;
    has(&words, &["Revision 1", "First issue"]);
    assert!(!words.contains("Draft"));
    d.sam.post("/api/schedules/light/issue", json!({"note": "Second", "reasons": [{"row_id": "r1", "reason": "Longer island", "day": "2026-01-05"}]})).await.is(200);
    has(&read(&d.sam, "/api/schedules/light/pdf").await, &["Revision 2", "Quantity 3 → 4", "Longer island", "January 5, 2026"]);
    has(&read(&d.sam, "/api/schedules/light/pdf?rev=1").await, &["Revision 1"]);
    d.sam.get("/api/schedules/light/pdf?rev=7").await.is(404);
}

#[tokio::test]
async fn a_link_prints_only_its_own_papers_and_only_once_they_are_sent() {
    let d = full().await;
    d.sam.post("/api/schedules/light/issue", json!({"note": "First", "reasons": []})).await.is(200);
    let inv: Invoice = d.sam.post("/api/projects/hill/invoices", json!({"is_final": false})).await.ok();
    let mut held = vec![];
    for (audience, target) in [("client", "hill"), ("vendor", "po"), ("trade", "hill")] {
        let link: ShareLink = d.sam.post(&format!("/api/links/{audience}/{target}"), json!({})).await.ok();
        held.push(d.w.holding(&link).await);
    }
    let papers = ["prop", inv.id.as_str(), "contract", "hill", "po", "po2", "light"];
    let mut opened = vec![];
    for (who, id) in &held {
        let mut mine = vec![];
        for p in papers {
            let status = who.get(&format!("/api/public/{id}/pdf/{p}")).await.status.as_u16();
            assert!(status == 200 || status == 404, "{p} {status}");
            if status == 200 { mine.push(p); }
        }
        opened.push(mine);
    }
    assert_eq!(opened, [vec!["prop"], vec!["po"], vec!["light"]], "a draft invoice, an unsigned contract and a draft order stay in the studio");
    d.sam.post(&format!("/api/invoices/{}/send", inv.id), json!({})).await.is(200);
    let (client, id) = &held[0];
    client.get(&format!("/api/public/{id}/pdf/{}", inv.id)).await.is(200);
}

#[tokio::test]
async fn a_picture_that_cannot_be_read_does_not_stop_the_page() {
    let d = full().await;
    let bad: FileInfo = d.sam.upload("a.png", PNG, false).await.ok();
    d.sql(&format!("UPDATE proposal_lines SET image = '{}'", bad.id)).await;
    has(&read(&d.sam, "/api/proposals/prop/pdf").await, &["$12,232.25"]);
}
