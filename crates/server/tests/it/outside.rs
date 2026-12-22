use crate::fixture::{Outside, Part, Studio, part};
use crate::world::{PNG, Reply};
use coord_core::types::*;
use serde_json::json;

/// Every number the studio pays and every vendor it buys from, in shapes easy to spot in a reply.
const SECRETS: [&str; 7] = ["7654321", "7,654,321", "76543", "3131313", "Quillfeather", "Brackenmoor", "markup"];

#[track_caller]
fn keeps_secrets(what: &str, r: Reply) {
    let text = String::from_utf8(r.is(200).bytes).unwrap();
    for secret in SECRETS {
        assert!(!text.contains(secret), "{what} shows {secret}: {text}");
    }
    for word in ["cost", "margin", "vendor"] {
        assert!(!text.to_lowercase().contains(word), "{what} mentions {word}: {text}");
    }
}

/// A sofa in two parts, priced by markup, with a spec that names its maker. Proposed.
async fn secretive() -> (Studio, Proposal) {
    let s = Studio::new().await;
    let (a, b) = (s.vendor("Quillfeather Mills"), s.vendor("Brackenmoor"));
    let linen = Part { com: true, ship_to: "Brackenmoor shop", ..part("Linen", &a, 1000, 7_654_321) };
    let sofa = s.item("Sofa", 0, 5_000, &[linen, part("Frame", &b, 1000, 7_654_321)]);
    s.run("UPDATE items SET fixed_price = NULL, markup = 3131313, notes = 'Quillfeather owes us', specs = '{\"Arms\":\"Rolled\",\"Maker\":\"Quillfeather mills, est. 1880\"}'");
    let p = s.proposed(&[&sofa]).await;
    (s, p)
}

#[tokio::test]
async fn the_clients_page_never_shows_costs_or_vendors() {
    let (s, p) = secretive().await;
    let client = s.client().await;
    keeps_secrets("home", client.get("/home").await);
    keeps_secrets("an answer", client.post(&format!("/lines/{}", p.lines[0].id), json!({"decision": "approved"})).await);
    keeps_secrets("signing", client.post(&format!("/proposals/{}/sign", p.id), json!({"name": "Dana"})).await);
    s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": ""})).await.is(200);
    let pos = s.ordered().await;
    for po in &pos {
        s.owner.post(&format!("/api/pos/{}/ack", po.po.id), json!({"eta": "2030-01-19"})).await.is(200);
    }
    keeps_secrets("home, once ordered", client.get("/home").await);
    let home = client.home().await;
    assert_eq!((home.items[0].step, home.items[0].eta.as_deref()), (PortalStep::Ordered, Some("2030-01-19")));

    s.run(&format!("UPDATE projects SET contract_status = 'sent', contract_snapshot = '{{\"file\":\"f1\",\"fields\":[],\"values\":{{}}}}' WHERE id = '{}'", s.project));
    keeps_secrets("signing the contract", client.post("/contract/sign", json!({"name": "Dana"})).await);
}

#[tokio::test]
async fn the_contractors_page_never_shows_costs_or_vendors() {
    let (s, p) = secretive().await;
    let schedule: Schedule = s.owner.post(&format!("/api/projects/{}/schedules", s.project), json!({"name": "Upholstery", "prefix": "U"})).await.ok();
    s.owner.post(&format!("/api/schedules/{}/rows", schedule.id), json!({"item_id": p.lines[0].item_id})).await.is(200);
    s.owner.post(&format!("/api/schedules/{}/issue", schedule.id), json!({"note": "", "reasons": []})).await.is(200);
    let trade = s.outside("trade", &s.project).await;
    keeps_secrets("schedules", trade.get("/schedules").await);
    assert_eq!(trade.get("/schedules").await.ok::<TradeHome>().schedules[0].rows[0].spec, "Arms: Rolled");
}

/// A vendor sees its own order: not the client, not the price they pay, not the other vendor.
#[tokio::test]
async fn a_vendor_sees_only_its_own_order() {
    let (s, p) = secretive().await;
    s.client().await.agree().await;
    s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": ""})).await.is(200);
    let pos = s.ordered().await;
    let (frame, linen) = (&pos[0], &pos[1]);
    let maker = s.outside("vendor", &frame.po.id).await;
    let theirs = s.component("Linen");
    let replies = [
        maker.get("/po").await,
        maker.post("/po/ack", json!({"vendor_ref": "B-1", "eta": "2030-02-01"})).await,
        maker.upload("/po/file?name=ack.png", PNG).await,
        maker.post("/po/shipments", json!({"carrier": "UPS", "number": "1Z9"})).await,
    ];
    let price = p.lines[0].price.0.to_string();
    for r in replies {
        let text = String::from_utf8(r.is(200).bytes).unwrap();
        for secret in ["Quillfeather", "Linen", "Hollis", "3131313", &price, &linen.po.id, "markup", "margin"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
    }
    let po: VendorPo = maker.get("/po").await.ok();
    assert_eq!((po.total, po.lines.len(), po.vendor_ref.as_str(), po.status), (Cents(7_654_321), 1, "B-1", PoStatus::Shipped));
    maker.upload(&format!("/po/cutting/{theirs}?name=c.png"), PNG).await.is(404);
    maker.upload(&format!("/po/cutting/{}?name=c.png", s.component("Frame")), PNG).await.is(409);
    assert_eq!(s.count("SELECT COUNT(*) FROM files"), 1, "a refused photo isn't kept");
    assert_eq!(s.count("SELECT private FROM files"), 1, "an acknowledgment shows prices");
    let good = s.text("SELECT group_concat(who || ' ' || text, '; ') FROM activity WHERE good = 1 AND target LIKE 'po:%'");
    assert_eq!(good, "Brackenmoor acknowledged HILL-01, arriving Feb 1".replace("HILL-01", &frame.po.code));

    s.owner.post(&format!("/api/pos/{}/cancel", linen.po.id), json!({})).await.is(200);
    let mill = s.outside("vendor", &linen.po.id).await;
    assert_eq!(mill.get("/po").await.ok::<VendorPo>().status, PoStatus::Cancelled);
    mill.post("/po/ack", json!({})).await.is(409);
    mill.upload("/po/file?name=ack.png", PNG).await.is(409);
}

#[tokio::test]
async fn an_acknowledgment_cannot_claim_someone_elses_file() {
    let s = Studio::new().await;
    s.clear(&[&s.item("Rug", 1, 0, &[part("Rug", &s.vendor("Loom"), 1000, 1)])]);
    let po = s.ordered().await.remove(0);
    let photo = s.photo().await;
    s.outside("vendor", &po.po.id).await.post("/po/ack", json!({"file": photo})).await.is(200);
    assert_eq!(s.count("SELECT private FROM files"), 0);
    assert!(s.po(&po.po.id).await.ack_file.is_none());
}

/// One link opens one project. Another project's lines and proposals aren't there.
#[tokio::test]
async fn a_client_reaches_only_their_own_project() {
    let (s, p) = secretive().await;
    let (project, room) = (coord::db::new_id(), coord::db::new_id());
    s.add_project(&project, &room, "Pine Cottage", "PINE", "The Reyes family");
    let next_door = s.outside("client", &project).await;
    assert_eq!(next_door.home().await.proposals.len(), 0);
    next_door.post(&format!("/lines/{}", p.lines[0].id), json!({"decision": "approved"})).await.is(404);
    next_door.post(&format!("/proposals/{}/sign", p.id), json!({"name": "Dana"})).await.is(404);
    assert_eq!(s.outside("trade", &project).await.get("/schedules").await.ok::<TradeHome>().schedules.len(), 0);
    let client = s.client().await;
    let sneaky = Outside { who: client.who.clone(), base: next_door.base.clone() };
    sneaky.get("/home").await.is(401);
}

#[tokio::test]
async fn drafts_stay_in_the_studio() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 100, 0, &[]);
    let draft: Proposal = s.owner.post(&format!("/api/projects/{}/proposals", s.project), json!({"item_ids": [rug]})).await.ok();
    s.run(&format!(
        "INSERT INTO invoices (id, project_id, number, status, created) VALUES ('d', '{0}', 1, 'draft', 0), ('s', '{0}', 2, 'sent', 0);
         INSERT INTO invoice_lines (invoice_id, position, kind, text, amount) VALUES ('s', 0, 'time', 'Design, 7.5 h', 525000), ('s', 1, 'upfront', 'Retainer', -450000);
         UPDATE projects SET contract_status = 'draft'", s.project));
    let client = s.client().await;
    let home = client.home().await;
    assert_eq!((home.proposals.len(), home.items.len(), home.contract.is_none()), (0, 0, true));
    assert_eq!((home.invoices.len(), home.invoices[0].total, home.studio.pay_instructions.as_str()), (1, Cents(75_000), "Wire to Example Bank"));
    client.post(&format!("/lines/{}", draft.lines[0].id), json!({"decision": "approved"})).await.is(404);
    client.post(&format!("/proposals/{}/sign", draft.id), json!({"name": "Dana"})).await.is(404);
    client.post("/contract/sign", json!({"name": "Dana"})).await.is(409);
}

#[tokio::test]
async fn signing_the_contract_and_paying_starts_the_project() {
    let s = Studio::new().await;
    s.run("UPDATE projects SET status = 'pending', upfront = 450000, contract_status = 'sent', contract_snapshot = '{\"file\":\"f1\",\"fields\":[],\"values\":{\"a\":\"Dana\"}}'");
    let client = s.client().await;
    let contract = client.home().await.contract.unwrap();
    assert_eq!((contract.file.as_str(), contract.upfront, contract.upfront_paid, contract.signed), ("f1", Cents(450_000), false, None));
    client.post("/contract/sign", json!({"name": ""})).await.is(422);
    let home: PortalHome = client.post("/contract/sign", json!({"name": "Dana Hollis"})).await.ok();
    let contract = home.contract.unwrap();
    assert!(contract.signed.is_some() && contract.signed_by == "Dana Hollis");
    client.post("/contract/sign", json!({"name": "Dana Hollis"})).await.is(409);
    assert_eq!(s.text("SELECT who || ' ' || text FROM activity WHERE good = 1"), "The Hollis family signed the contract");
}

/// A phone photo is bigger than the usual request.
#[tokio::test]
async fn a_large_cutting_photo_fits() {
    let s = Studio::new().await;
    let mill = s.vendor("Mill");
    let linen = Part { com: true, ..part("Linen", &mill, 1000, 1) };
    s.clear(&[&s.item("Sofa", 1, 0, &[linen])]);
    let po = s.ordered().await.remove(0);
    let mut photo = PNG.to_vec();
    photo.resize(6 * 1024 * 1024, 0);
    let vendor = s.outside("vendor", &po.po.id).await;
    let path = format!("/po/cutting/{}?name=big.png&lot=9", s.component("Linen"));
    let po: VendorPo = vendor.upload(&path, photo.leak()).await.ok();
    vendor.get(&format!("/files/{}", po.lines[0].cutting_file.as_ref().unwrap())).await.is(200);
    vendor.upload(&path, b"not a picture").await.is(422);
}

/// A signature is only for the words and prices that were on the client's screen.
#[tokio::test]
async fn nobody_signs_what_changed_while_they_were_reading() {
    let s = Studio::new().await;
    let (rug, lamp) = (s.item("Rug", 100_000, 0, &[]), s.item("Lamp", 50_000, 0, &[]));
    s.proposed(&[&rug, &lamp]).await;
    let client = s.client().await;
    let p = client.home().await.proposals.remove(0);
    client.say(&p.lines[0].id, "approved", "").await;
    let read = client.say(&p.lines[1].id, "declined", "").await.proposals.remove(0);
    // In another tab they say yes to the lamp as well.
    client.say(&p.lines[1].id, "approved", "").await;
    let sign = |seen: &str| json!({"name": "Dana Hollis", "seen": seen});
    client.post(&format!("/proposals/{}/sign", p.id), sign(&read.stamp)).await.is(409);
    let now = client.home().await.proposals.remove(0);
    assert!(now.signed.is_none());
    client.post(&format!("/proposals/{}/sign", p.id), sign(&now.stamp)).await.is(200);
}

#[tokio::test]
async fn a_contract_that_changed_is_not_signed() {
    let s = Studio::new().await;
    s.run("UPDATE projects SET status = 'pending', upfront = 450000, contract_status = 'sent', contract_snapshot = '{\"file\":\"f1\",\"fields\":[],\"values\":{\"a\":\"Dana\"}}'");
    let client = s.client().await;
    let read = client.home().await.contract.unwrap().stamp;
    s.run("UPDATE projects SET upfront = 900000");
    client.post("/contract/sign", json!({"name": "Dana", "seen": read})).await.is(409);
    let now = client.home().await.contract.unwrap().stamp;
    client.post("/contract/sign", json!({"name": "Dana", "seen": now})).await.is(200);
}
