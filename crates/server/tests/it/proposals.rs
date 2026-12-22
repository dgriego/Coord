use crate::fixture::{Studio, part};
use coord_core::types::*;
use serde_json::json;

fn money(p: &Proposal) -> (i64, i64, i64, i64) {
    (p.subtotal.0, p.freight.0, p.tax.0, p.total.0)
}

#[tokio::test]
async fn the_policys_own_sofa() {
    let s = Studio::new().await;
    let sofa = s.item("Sofa", 1_000_000, 80_000, &[part("Frame", &s.vendor("Alder"), 1000, 400_000)]);
    let p = s.proposed(&[&sofa]).await;
    assert_eq!(money(&p), (1_000_000, 80_000, 89_100, 1_169_100));

    let home = s.client().await.agree().await;
    assert_eq!(home.proposals[0].total, Cents(1_169_100));
    let paid: Proposal = s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": "Check 1042"})).await.ok();
    assert_eq!((paid.status, paid.received, paid.payments[0].amount), (ProposalStatus::Paid, Cents(1_169_100), Cents(1_169_100)));
    assert_eq!(s.text("SELECT client FROM items"), "paid");
    assert_eq!(s.count("SELECT COUNT(*) FROM components WHERE column_id IS NOT NULL"), 1);
}

/// Sofa, rug and lamp from docs/acceptance.md, stories 1 and 2.
#[tokio::test]
async fn yes_to_the_sofa_and_no_to_the_lamp() {
    let s = Studio::new().await;
    let v = s.vendor("Alder");
    let sofa = s.item("Alder sofa", 0, 65_000, &[part("Frame", &v, 1000, 400_000), part("Wren linen", &v, 14_500, 12_000)]);
    s.run("UPDATE items SET fixed_price = NULL, markup = 350000");
    let rug = s.item("Rug", 320_000, 0, &[part("Rug", &v, 1000, 100_000)]);
    let lamp = s.item("Lamp", 48_000, 4_000, &[part("Lamp", &v, 1000, 10_000)]);
    let p = s.proposed(&[&sofa, &rug, &lamp]).await;
    assert_eq!(p.lines[0].price, Cents(774_900));
    assert_eq!(p.total, Cents(1_311_882));

    let client = s.client().await;
    let home = client.home().await;
    assert_eq!(home.proposals[0].total, Cents(0), "nothing is agreed yet");
    let lines = &home.proposals[0].lines;
    client.say(&lines[0].id, "approved", "").await;
    client.say(&lines[1].id, "approved", "Love it").await;
    let sign = format!("/proposals/{}/sign", p.id);
    client.post(&sign, json!({"name": "Dana Hollis"})).await.is(409);
    let home = client.say(&lines[2].id, "declined", "Too tall for the console").await;
    assert_eq!(home.proposals[0].total, Cents(1_255_592), "the total moves as they decide");
    assert_eq!(s.text("SELECT client || ': ' || client_note FROM items WHERE name = 'Lamp'"), "declined: Too tall for the console", "a no is heard right away");
    assert_eq!(s.text("SELECT client FROM items WHERE name = 'Rug'"), "proposed", "a yes counts once it's signed");
    assert_eq!(s.owner.get(&format!("/api/proposals/{}", p.id)).await.ok::<Proposal>().total, Cents(1_311_882), "the studio sees every line until it's signed");

    s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": ""})).await.is(409);
    client.post(&sign, json!({"name": "  "})).await.is(422);
    let home: PortalHome = client.post(&sign, json!({"name": "Dana Hollis"})).await.ok();
    assert_eq!((home.proposals[0].total, home.proposals[0].signed_by.as_str()), (Cents(1_255_592), "Dana Hollis"));
    client.post(&sign, json!({"name": "Dana Hollis"})).await.is(409);
    client.post(&format!("/lines/{}", lines[2].id), json!({"decision": "approved"})).await.is(409);
    assert_eq!(s.text("SELECT who || ' ' || text FROM activity WHERE good = 1"), "The Hollis family signed proposal 1");
    assert_eq!(s.text("SELECT client_note FROM items WHERE name = 'Rug'"), "Love it");
    part_then_whole(&s, &p.id).await;
}

/// A part payment orders nothing. The rest clears what was approved, and extra money is a visible credit.
async fn part_then_whole(s: &Studio, id: &Id) {
    let pay = format!("/api/proposals/{id}/payments");
    let on_board = "SELECT COUNT(*) FROM components WHERE column_id IS NOT NULL";
    let half: Proposal = s.owner.post(&pay, json!({"amount": 600_000, "note": "Wire"})).await.ok();
    assert_eq!((half.status, half.total - half.received, s.count(on_board)), (ProposalStatus::Signed, Cents(655_592), 0));
    s.owner.post(&pay, json!({"amount": 0, "note": ""})).await.is(422);
    s.owner.post(&pay, json!({"amount": -5, "note": ""})).await.is(422);
    let whole: Proposal = s.owner.post(&pay, json!({"note": "Wire"})).await.ok();
    assert_eq!((whole.status, whole.received, s.count(on_board)), (ProposalStatus::Paid, Cents(1_255_592), 3));
    assert_eq!(s.text("SELECT client FROM items WHERE name = 'Lamp'"), "declined");
    s.owner.post(&pay, json!({"note": ""})).await.is(409);
    let over: Proposal = s.owner.post(&pay, json!({"amount": 100, "note": "Extra", "on": "2026-11-02"})).await.ok();
    assert_eq!((over.received - over.total, over.payments.len()), (Cents(100), 3));

    // Taking the extra back changes nothing. Taking the money back closes the board again.
    let id_of = |note: &str| over.payments.iter().find(|p| p.note == note).unwrap().id.clone();
    s.owner.delete(&format!("/api/payments/{}", id_of("Extra"))).await.is(204);
    assert_eq!(s.count(on_board), 3);
    s.owner.delete(&format!("/api/payments/{}", id_of("Wire"))).await.is(204);
    assert_eq!((s.count(on_board), s.text("SELECT status FROM proposals")), (0, "signed".into()));
    assert_eq!(s.count("SELECT COUNT(*) FROM items WHERE client = 'approved' AND cleared IS NULL"), 2);
}

#[tokio::test]
async fn a_payment_stays_while_its_items_are_on_an_order() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 320_000, 0, &[part("Rug", &s.vendor("Loom"), 1000, 100_000)]);
    let p = s.proposed(&[&rug]).await;
    s.client().await.agree().await;
    let paid: Proposal = s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": ""})).await.ok();
    let po = s.ordered().await.remove(0);
    let payment = format!("/api/payments/{}", paid.payments[0].id);
    s.owner.delete(&payment).await.is(409);
    assert_eq!(s.count("SELECT COUNT(*) FROM payments"), 1, "refusing undoes the removal");
    s.owner.post(&format!("/api/pos/{}/cancel", po.po.id), json!({})).await.is(200);
    s.owner.delete(&payment).await.is(204);
}

#[tokio::test]
async fn a_draft_follows_its_items_and_sending_freezes_it() {
    let s = Studio::new().await;
    let v = s.vendor("Loom");
    let (rug, lamp) = (s.item("Rug", 100_000, 0, &[part("Rug", &v, 1000, 50_000)]), s.item("Lamp", 10_000, 0, &[]));
    s.run("UPDATE items SET specs = '{\"Size\":\"8 x 10\",\"Maker\":\"By Loom of Maine\"}' WHERE name = 'Rug'");
    let base = format!("/api/projects/{}/proposals", s.project);
    let p: Proposal = s.owner.post(&base, json!({"item_ids": [rug, rug, lamp], "note": "First pass"})).await.ok();
    assert_eq!((p.version, p.lines.len(), p.lines[0].room.as_str(), p.lines[0].detail.as_str()), (1, 2, "Living room", "Size: 8 x 10"));
    s.run("UPDATE items SET fixed_price = 110000 WHERE name = 'Rug'; UPDATE projects SET tax = 100000; DELETE FROM items WHERE name = 'Lamp'");
    let path = format!("/api/proposals/{}", p.id);
    let live: Proposal = s.owner.get(&path).await.ok();
    assert_eq!(money(&live), (110_000, 0, 11_000, 121_000));
    s.owner.post(&format!("{path}/send"), json!({})).await.is(200);
    s.run("UPDATE items SET fixed_price = 999999, name = 'Other'; UPDATE projects SET tax = 0");
    let sent: Proposal = s.owner.get(&path).await.ok();
    assert_eq!((money(&sent), sent.lines[0].name.as_str()), ((110_000, 0, 11_000, 121_000), "Rug"));

    s.owner.post(&format!("{path}/send"), json!({})).await.is(409);
    s.owner.patch(&path, json!({"note": "Later"})).await.is(409);
    s.owner.delete(&path).await.is(409);
}

#[tokio::test]
async fn sending_needs_an_active_project_and_something_to_send() {
    let s = Studio::new().await;
    let base = format!("/api/projects/{}/proposals", s.project);
    let empty: Proposal = s.owner.post(&base, json!({"item_ids": []})).await.ok();
    s.owner.post(&format!("/api/proposals/{}/send", empty.id), json!({})).await.is(409);
    let rug = s.item("Rug", 100, 0, &[]);
    s.owner.patch(&format!("/api/proposals/{}", empty.id), json!({"item_ids": [rug]})).await.is(200);
    s.run("UPDATE projects SET status = 'pending'");
    s.owner.post(&format!("/api/proposals/{}/send", empty.id), json!({})).await.is(409);
    s.owner.delete(&format!("/api/proposals/{}", empty.id)).await.is(204);

    let (project, room) = (coord::db::new_id(), coord::db::new_id());
    s.add_project(&project, &room, "Other", "OTH", "Someone else");
    s.owner.post(&format!("/api/projects/{project}/proposals"), json!({"item_ids": [rug]})).await.is(422);
    s.owner.get("/api/projects/nothing/proposals").await.is(404);
}

#[tokio::test]
async fn a_newer_proposal_replaces_the_one_it_overlaps() {
    let s = Studio::new().await;
    let (rug, lamp) = (s.item("Rug", 100_000, 0, &[]), s.item("Lamp", 10_000, 0, &[]));
    let first = s.proposed(&[&rug, &lamp]).await;
    let client = s.client().await;
    let old = client.home().await.proposals[0].lines[0].id.clone();
    let second = s.proposed(&[&rug]).await;
    assert_eq!(second.version, 2);
    let all: Vec<Proposal> = s.owner.get(&format!("/api/projects/{}/proposals", s.project)).await.ok();
    assert_eq!(all.iter().map(|p| p.status).collect::<Vec<_>>(), [ProposalStatus::Sent, ProposalStatus::Replaced]);
    assert_eq!(s.text("SELECT client FROM items WHERE name = 'Lamp'"), "none", "nobody is asking about the lamp now");
    client.post(&format!("/lines/{old}"), json!({"decision": "approved"})).await.is(409);
    client.post(&format!("/proposals/{}/sign", first.id), json!({"name": "Dana"})).await.is(409);
    assert_eq!(client.home().await.proposals.len(), 1);

    client.agree().await;
    let third: Proposal = s.owner.post(&format!("/api/projects/{}/proposals", s.project), json!({"item_ids": [rug]})).await.ok();
    s.owner.post(&format!("/api/proposals/{}/send", third.id), json!({})).await.is(409);
}

#[tokio::test]
async fn saying_no_to_everything_leaves_nothing_to_sign() {
    let s = Studio::new().await;
    let p = s.proposed(&[&s.item("Rug", 100_000, 0, &[])]).await;
    let client = s.client().await;
    client.say(&p.lines[0].id, "declined", "").await;
    let r = client.post(&format!("/proposals/{}/sign", p.id), json!({"name": "Dana"})).await.is(409);
    assert!(r.json()["message"].as_str().unwrap().contains("nothing to sign"));
    client.say(&p.lines[0].id, "approved", "").await;
    client.post(&format!("/proposals/{}/sign", p.id), json!({"name": "Dana"})).await.is(200);
}

#[tokio::test]
async fn the_studio_knows_when_a_proposal_was_seen() {
    let s = Studio::new().await;
    let p = s.proposed(&[&s.item("Rug", 100_000, 0, &[])]).await;
    assert!(p.opened.is_none());
    s.client().await.home().await;
    assert!(s.owner.get(&format!("/api/proposals/{}", p.id)).await.ok::<Proposal>().opened.is_some());
}

#[tokio::test]
async fn removing_the_first_payment_waits_for_it_again_unless_hours_were_invoiced() {
    let s = Studio::new().await;
    s.run("UPDATE projects SET upfront = 450000, upfront_paid = 1");
    s.run(&format!("INSERT INTO payments (id, project_id, kind, target_id, amount, note, day) VALUES ('pay1', '{0}', 'upfront', '{0}', 450000, '', '2026-01-02')", s.project));
    s.run(&format!("INSERT INTO invoices (id, project_id, number, status, upfront_used, created) VALUES ('inv1', '{}', 1, 'sent', 100, 0)", s.project));
    s.owner.delete("/api/payments/pay1").await.is(409);
    s.run("DELETE FROM invoices");
    s.owner.delete("/api/payments/pay1").await.is(204);
    assert_eq!(s.text("SELECT status FROM projects"), "pending");
    assert_eq!(s.count("SELECT COUNT(*) FROM projects WHERE upfront_paid IS NULL"), 1);
}

#[tokio::test]
async fn an_invoice_is_owed_again_when_its_payment_is_removed() {
    let s = Studio::new().await;
    s.run(&format!(
        "INSERT INTO invoices (id, project_id, number, status, created, paid) VALUES ('inv1', '{0}', 1, 'paid', 0, 1);
         INSERT INTO invoice_lines (invoice_id, position, kind, text, amount) VALUES ('inv1', 0, 'time', 'Design', 5000);
         INSERT INTO payments (id, project_id, kind, target_id, amount, note, day) VALUES ('a', '{0}', 'invoice', 'inv1', 5000, '', '2026-01-02'), ('b', '{0}', 'invoice', 'inv1', 10, '', '2026-01-02')", s.project));
    s.owner.delete("/api/payments/b").await.is(204);
    assert_eq!(s.text("SELECT status FROM invoices"), "paid");
    s.owner.delete("/api/payments/a").await.is(204);
    assert_eq!(s.text("SELECT status FROM invoices"), "sent");
}

#[tokio::test]
async fn what_the_client_signed_for_stays_put_while_costs_move() {
    let s = Studio::new().await;
    let v = s.vendor("Alder");
    let sofa = s.item("Sofa", 0, 65_000, &[part("Frame", &v, 1000, 400_000)]);
    s.run("UPDATE items SET fixed_price = NULL, markup = 350000");
    s.proposed(&[&sofa]).await;
    // Changed after sending, before the signature: the client signs what they were sent.
    let at = format!("/api/items/{sofa}");
    s.owner.patch(&at, json!({"freight": 99_000, "pricing": {"mode": "markup", "markup": 500_000}})).await.is(200);
    s.client().await.agree().await;
    let agreed: Item = s.owner.get(&at).await.ok();
    assert_eq!((agreed.agreed, agreed.price, agreed.freight), (true, Cents(540_000), Cents(65_000)));

    for change in [json!({"freight": 1}), json!({"qty": 2}), json!({"pricing": {"mode": "fixed", "price": 1}})] {
        s.owner.patch(&at, change).await.is(409);
    }
    let frame = &agreed.components[0];
    let dearer = json!({"qty": 1, "components": [{"id": frame.id, "name": "Frame", "vendor_id": v, "qty": 1000, "unit": "ea", "unit_cost": 450_000, "com": false, "ship_to": ""}]});
    let now: Item = s.owner.patch(&at, dearer).await.ok();
    assert_eq!((now.price, now.costs.unwrap().margin), (Cents(540_000), Cents(90_000)), "the studio makes less, the client pays the same");
}

#[tokio::test]
async fn a_signed_proposal_can_be_taken_back_until_money_moves() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 320_000, 0, &[part("Rug", &s.vendor("Loom"), 1000, 100_000)]);
    let first = s.proposed(&[&rug]).await;
    let revise = |id: &Id| format!("/api/proposals/{id}/revise");

    // Still unsigned: the client keeps the one they have until the new one is sent.
    let second: Proposal = s.owner.post(&revise(&first.id), json!({})).await.ok();
    assert_eq!((second.status, second.version, second.lines.len(), s.count("SELECT COUNT(*) FROM proposals WHERE status = 'sent'")), (ProposalStatus::Draft, 2, 1, 1));
    s.owner.post(&revise(&second.id), json!({})).await.is(409);

    let client = s.client().await;
    client.agree().await;
    let pay = format!("/api/proposals/{}/payments", first.id);
    let half: Proposal = s.owner.post(&pay, json!({"amount": 100, "note": ""})).await.ok();
    assert_eq!(client.home().await.proposals[0].received, Cents(100), "the client sees what came in");
    s.owner.post(&revise(&first.id), json!({})).await.is(409);
    s.owner.delete(&format!("/api/payments/{}", half.payments[0].id)).await.is(204);

    s.owner.post(&revise(&first.id), json!({})).await.is(200);
    let item: Item = s.owner.get(&format!("/api/items/{rug}")).await.ok();
    assert_eq!((item.client, item.agreed), (ClientState::None, false));
    assert!(client.home().await.proposals.is_empty(), "the old agreement is gone from their page");
    s.owner.patch(&format!("/api/items/{rug}"), json!({"freight": 5_000})).await.is(200);
    s.owner.post(&pay, json!({"note": ""})).await.is(409);
}

#[tokio::test]
async fn taking_one_proposal_back_leaves_what_another_agreed_to_alone() {
    let s = Studio::new().await;
    let v = s.vendor("Alder");
    let (sofa, lamp) = (s.item("Sofa", 900_000, 0, &[part("Sofa", &v, 1000, 500_000)]), s.item("Lamp", 48_000, 0, &[part("Lamp", &v, 1000, 10_000)]));
    let first = s.proposed(&[&sofa, &lamp]).await;
    let client = s.client().await;
    let lines = client.home().await.proposals[0].lines.iter().map(|l| l.id.clone()).collect::<Vec<_>>();
    client.say(&lines[0], "approved", "").await;
    client.say(&lines[1], "declined", "Too tall").await;
    client.post(&format!("/proposals/{}/sign", first.id), json!({"name": "Dana Hollis"})).await.is(200);

    // A shorter lamp, offered again and signed for. Then the sofa turns out to need changes.
    let second = s.proposed(&[&lamp]).await;
    client.agree().await;
    let again: Proposal = s.owner.post(&format!("/api/proposals/{}/revise", first.id), json!({})).await.ok();
    assert_eq!(again.lines.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Sofa"]);
    let lamp: Item = s.owner.get(&format!("/api/items/{lamp}")).await.ok();
    assert_eq!((lamp.client, lamp.agreed, lamp.price), (ClientState::Approved, true, Cents(48_000)));
    let paid: Proposal = s.owner.post(&format!("/api/proposals/{}/payments", second.id), json!({"note": ""})).await.ok();
    assert_eq!(paid.status, ProposalStatus::Paid);
}
