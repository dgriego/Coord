use crate::fixture::{Part, Studio, part};
use crate::world::PNG;
use coord_core::types::*;
use serde_json::json;

/// The sofa from docs/acceptance.md: a frame from the workroom, and fabric from the mill that ships to it.
async fn sofa(s: &Studio) -> (PoDetail, PoDetail) {
    let (mill, workroom) = (s.vendor("Linen Mill"), s.vendor("Workroom"));
    let linen = Part { name: "Wren linen", vendor: Some(&mill), qty: 14_500, cost: 12_000, com: true, ship_to: "Workroom, 4 Mill St" };
    let sofa = s.item("Sofa", 774_900, 65_000, &[part("Frame", &workroom, 1000, 400_000), linen]);
    s.clear(&[&sofa]);
    let mut pos = s.ordered().await.into_iter();
    (pos.next().unwrap(), pos.next().unwrap())
}

#[tokio::test]
async fn fabric_goes_from_the_mill_to_the_workroom_once_its_cutting_is_approved() {
    let s = Studio::new().await;
    let (mill, workroom) = sofa(&s).await;
    assert_eq!((mill.po.total, workroom.po.total), (Some(Cents(174_000)), Some(Cents(400_000))));
    assert_eq!((mill.po.ship_to.as_str(), workroom.po.ship_to.as_str()), ("Workroom, 4 Mill St", "Receiver, 9 Dock Rd"));
    let mut codes = [mill.po.code.as_str(), workroom.po.code.as_str()];
    codes.sort_unstable();
    assert_eq!(codes, ["HILL-01", "HILL-02"]);
    let (linen, frame) = (s.component("Wren linen"), s.component("Frame"));
    assert_eq!((mill.components[0].cfa, workroom.components[0].cfa), (CfaStatus::Waiting, CfaStatus::Off));

    // The mill can't ship it, on its own page or through the studio.
    let vendor = s.outside("vendor", &mill.po.id).await;
    let truck = json!({"carrier": "FedEx Freight", "number": "7712 3344", "eta": "2030-01-19"});
    let r = vendor.post("/po/shipments", truck.clone()).await.is(409);
    assert_eq!(r.json()["message"], "Wren linen can't ship until its cutting is approved.");
    s.owner.post(&format!("/api/pos/{}/shipments", mill.po.id), truck.clone()).await.is(409);
    s.advance(&linen, OrderStage::Shipped).await.is(409);
    s.advance(&linen, OrderStage::Installed).await.is(409);
    s.owner.post("/api/receive", json!({"component_ids": [linen], "damaged": false, "note": ""})).await.is(409);
    s.advance(&linen, OrderStage::Making).await.is(200);

    // A first cutting is refused, and the mill sees why.
    let cfa = format!("/api/components/{linen}/cfa");
    s.owner.post(&cfa, json!({"approve": true})).await.is(409);
    let po: VendorPo = vendor.upload(&format!("/po/cutting/{linen}?name=cut.png&lot=4471"), PNG).await.ok();
    assert_eq!(po.lines[0].cfa, CfaStatus::Review);
    let seen = s.po(&mill.po.id).await;
    assert_eq!((seen.po.flag.as_deref(), seen.components[0].cfa_lot.as_str()), (Some("Cutting to approve"), "4471"));
    s.advance(&linen, OrderStage::Shipped).await.is(409);
    s.owner.post(&cfa, json!({"approve": false})).await.is(422);
    s.owner.post(&cfa, json!({"approve": false, "note": "Too pink"})).await.is(200);
    let po: VendorPo = vendor.get("/po").await.ok();
    assert_eq!((po.lines[0].cfa, po.lines[0].cfa_note.as_str()), (CfaStatus::Rejected, "Too pink"));
    vendor.post("/po/shipments", truck.clone()).await.is(409);

    // The second comes by mail and is right.
    let photo = s.photo().await;
    let item: Item = s.owner.post(&format!("/api/components/{linen}/cutting"), json!({"file_id": photo, "lot": "4502"})).await.ok();
    assert_eq!(item.flag.as_deref(), Some("Cutting to approve"));
    s.owner.post(&cfa, json!({"approve": true})).await.is(200);
    vendor.upload(&format!("/po/cutting/{linen}?name=cut.png"), PNG).await.is(409);
    let po: VendorPo = vendor.post("/po/shipments", truck).await.ok();
    assert_eq!((po.status, po.shipments[0].track_url.as_deref()), (PoStatus::Shipped, Some("https://www.fedex.com/fedextrack/?trknbr=77123344")));

    // The workroom's own order never waited for any of this.
    s.outside("vendor", &workroom.po.id).await.post("/po/ack", json!({"vendor_ref": "W-9"})).await.is(200);
    s.advance(&frame, OrderStage::Making).await.is(200);
    let history = s.text("SELECT group_concat(who || ' ' || text, '; ') FROM (SELECT * FROM activity WHERE text LIKE '%cutting%' ORDER BY n)");
    assert_eq!(history, "Linen Mill added a cutting for Wren linen, lot 4471; Sam Rivera refused the cutting for Wren linen, lot 4471: Too pink; Sam Rivera added a cutting for Wren linen, lot 4502; Sam Rivera approved the cutting for Wren linen, lot 4502");
}

#[tokio::test]
async fn orders_are_grouped_by_vendor_and_address_and_numbered_when_sent() {
    let s = Studio::new().await;
    let (a, b) = (s.vendor("Alder"), s.vendor("Birch"));
    let one = s.item("Chair", 1, 0, &[part("Chair", &a, 4000, 11_788)]);
    let two = s.item("Table", 1, 0, &[part("Table", &a, 1000, 100), Part { ship_to: "Site", ..part("Leaf", &a, 1000, 100) }, part("Base", &b, 2_300, 105)]);
    s.item("Unpaid", 1, 0, &[part("Unpaid", &b, 1000, 100)]);
    let path = format!("/api/projects/{}/pos", s.project);
    s.owner.post(&path, json!({"component_ids": []})).await.is(409);
    s.clear(&[&one, &two]);
    let first: Vec<Po> = s.owner.post(&path, json!({"component_ids": [s.component("Chair")]})).await.ok();
    assert_eq!((first[0].total, first[0].code.as_str(), first[0].status), (Some(Cents(47_152)), "Draft", PoStatus::Draft));
    let rest: Vec<Po> = s.owner.post(&path, json!({"component_ids": []})).await.ok();
    assert_eq!(rest.len(), 3, "the table joins the draft that already fits");
    let mut totals: Vec<_> = rest.iter().map(|p| p.total.unwrap().0).collect();
    totals.sort_unstable();
    assert_eq!(totals, [100, 242, 47_252], "$1.05 for 2.3 yards is $2.42");
    s.owner.post(&path, json!({"component_ids": []})).await.is(409);
    s.owner.post(&path, json!({"component_ids": [s.component("Unpaid")]})).await.is(409);
    s.owner.post(&path, json!({"component_ids": ["nothing"]})).await.is(422);

    s.owner.delete(&format!("/api/pos/{}", rest[0].id)).await.is(204);
    let sent: PoDetail = s.owner.post(&format!("/api/pos/{}/send", rest[1].id), json!({})).await.ok();
    assert_eq!((sent.po.code.as_str(), sent.po.status), ("HILL-01", PoStatus::Sent), "a deleted draft uses no number");
    assert!(sent.link.unwrap().url.contains("/open#"));
    s.owner.delete(&format!("/api/pos/{}", rest[1].id)).await.is(409);
    s.owner.post(&format!("/api/pos/{}/send", rest[1].id), json!({})).await.is(409);
}

#[tokio::test]
async fn a_part_without_a_vendor_is_named() {
    let s = Studio::new().await;
    let lamp = s.item("Paper lamp", 1, 0, &[Part { name: "Shade", vendor: None, qty: 1000, cost: 1, com: false, ship_to: "" }]);
    s.clear(&[&lamp]);
    let r = s.owner.post(&format!("/api/projects/{}/pos", s.project), json!({"component_ids": []})).await.is(409);
    assert_eq!(r.json()["message"], "Part of Paper lamp has no vendor yet. Add one, then order it.");
}

/// One rug on one sent order.
async fn rug(s: &Studio) -> (PoDetail, Id) {
    let rug = s.item("Rug", 320_000, 0, &[part("Rug", &s.vendor("Loom"), 1000, 100_000)]);
    s.clear(&[&rug]);
    (s.ordered().await.remove(0), s.component("Rug"))
}

#[tokio::test]
async fn an_order_follows_its_lines() {
    let s = Studio::new().await;
    let (po, rug) = rug(&s).await;
    let path = format!("/api/pos/{}", po.po.id);
    s.advance(&rug, OrderStage::ToOrder).await.is(409);
    let acked: PoDetail = s.owner.post(&format!("{path}/ack"), json!({"vendor_ref": "SO-88", "eta": "2030-01-14"})).await.ok();
    assert_eq!((acked.po.status, acked.po.eta.as_deref(), acked.components[0].stage), (PoStatus::Acknowledged, Some("2030-01-14"), Some(OrderStage::Acknowledged)));
    let later: PoDetail = s.owner.post(&format!("{path}/ack"), json!({"eta": "2030-01-19"})).await.ok();
    assert_eq!((later.po.vendor_ref.as_str(), later.activity[0].text.as_str()), ("SO-88", "changed when HILL-01 arrives to Jan 19"));

    let shipped: PoDetail = s.owner.post(&format!("{path}/shipments"), json!({"carrier": "Local van", "number": "", "eta": "2030-01-20"})).await.ok();
    assert_eq!((shipped.po.status, shipped.po.eta.as_deref(), shipped.shipments[0].track_url.as_deref()), (PoStatus::Shipped, Some("2030-01-20"), None));
    let back: PoDetail = s.owner.delete(&format!("/api/shipments/{}", shipped.shipments[0].id)).await.ok();
    assert_eq!((back.po.status, back.po.eta.as_deref()), (PoStatus::Acknowledged, Some("2030-01-19")));

    s.owner.post("/api/receive", json!({"component_ids": [rug], "damaged": false, "note": ""})).await.is(200);
    assert_eq!(s.po(&po.po.id).await.po.status, PoStatus::Received);
    s.owner.post(&format!("{path}/ack"), json!({"vendor_ref": "SO-89"})).await.is(200);
    assert_eq!(s.po(&po.po.id).await.po.status, PoStatus::Received, "a late acknowledgment moves nothing back");
    s.owner.post(&format!("{path}/cancel"), json!({})).await.is(409);
    assert_eq!(s.count("SELECT COUNT(*) FROM activity WHERE good = 1"), 1);
}

#[tokio::test]
async fn damaged_stays_flagged_until_a_good_one_arrives() {
    let s = Studio::new().await;
    let (po, rug) = rug(&s).await;
    let items: Vec<Item> = s.owner.post("/api/receive", json!({"component_ids": [rug], "damaged": true, "note": "Torn edge", "photo": s.photo().await})).await.ok();
    assert_eq!((items[0].flag.as_deref(), items[0].journey), (Some("Damaged"), Journey::Received));
    assert_eq!(s.po(&po.po.id).await.po.flag.as_deref(), Some("Damaged"));
    s.advance(&rug, OrderStage::Installed).await.is(409);
    s.advance(&rug, OrderStage::Making).await.is(200);
    assert_eq!(s.po(&po.po.id).await.po.flag.as_deref(), Some("Damaged"));
    let items: Vec<Item> = s.owner.post("/api/receive", json!({"component_ids": [rug], "damaged": false, "note": ""})).await.ok();
    assert_eq!(items[0].flag, None);
    assert!(items[0].components[0].receive_photo.is_some(), "the photo of the damage stays");
    assert_eq!(s.count("SELECT COUNT(*) FROM activity WHERE text = 'received Rug for Rug damaged: Torn edge'"), 1);
}

#[tokio::test]
async fn cancelling_lets_the_lines_be_ordered_again() {
    let s = Studio::new().await;
    let (mill, _) = sofa(&s).await;
    let linen = s.component("Wren linen");
    s.owner.post(&format!("/api/components/{linen}/cutting"), json!({"file_id": s.photo().await, "lot": "1"})).await.is(200);
    s.owner.post(&format!("/api/components/{linen}/cfa"), json!({"approve": true})).await.is(200);
    let gone: PoDetail = s.owner.post(&format!("/api/pos/{}/cancel", mill.po.id), json!({})).await.ok();
    assert_eq!((gone.po.status, gone.components.len()), (PoStatus::Cancelled, 0));
    assert_eq!(gone.activity[0].text, format!("cancelled {}, Wren linen", mill.po.code), "what was on it stays in the history");
    s.owner.post(&format!("/api/pos/{}/ack", mill.po.id), json!({})).await.is(409);
    let again = s.ordered().await;
    assert_eq!((again.len(), again[0].po.code.as_str(), again[0].components[0].cfa), (1, "HILL-03", CfaStatus::Waiting), "new fabric, new cutting");
}

#[tokio::test]
async fn nothing_moves_before_its_order_is_sent() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 1, 0, &[part("Rug", &s.vendor("Loom"), 1000, 1)]);
    let id = s.component("Rug");
    s.advance(&id, OrderStage::ToOrder).await.is(409);
    s.clear(&[&rug]);
    s.advance(&id, OrderStage::Sent).await.is(409);
    s.owner.post("/api/receive", json!({"component_ids": [id], "damaged": false, "note": ""})).await.is(409);
    let drafts: Vec<Po> = s.owner.post(&format!("/api/projects/{}/pos", s.project), json!({"component_ids": [id]})).await.ok();
    s.advance(&id, OrderStage::Sent).await.is(409);
    s.owner.patch(&format!("/api/pos/{}", drafts[0].id), json!({"notes": "Call first", "ship_to": "Site"})).await.is(200);
    s.owner.post(&format!("/api/pos/{}/send", drafts[0].id), json!({})).await.is(200);
    s.owner.patch(&format!("/api/pos/{}", drafts[0].id), json!({"ship_to": "Elsewhere"})).await.is(409);
    s.owner.patch(&format!("/api/pos/{}", drafts[0].id), json!({"eta": "2030-02-30"})).await.is(422);
    let po: PoDetail = s.owner.patch(&format!("/api/pos/{}", drafts[0].id), json!({"eta": "2030-02-01"})).await.ok();
    assert_eq!((po.po.eta.as_deref(), po.notes.as_str(), po.po.ship_to.as_str()), (Some("2030-02-01"), "Call first", "Site"));
}

/// Someone who can't see costs runs the orders without ever being sent an amount.
#[tokio::test]
async fn costs_stay_hidden_from_someone_who_runs_the_orders() {
    let s = Studio::new().await;
    let lee = s.w.teammate(&s.owner, "lee@example.com", false).await;
    let vendor = s.vendor("Loom");
    let rug = s.item("Rug", 320_000, 0, &[part("Rug", &vendor, 3000, 7_654_321)]);
    s.clear(&[&rug]);
    let po = s.ordered().await.remove(0);
    let ack = s.owner.upload("ack.png", PNG, false).await.ok::<FileInfo>().id;
    s.owner.post(&format!("/api/pos/{}/ack", po.po.id), json!({"file": ack})).await.is(200);
    let rug = s.component("Rug");
    let replies = [
        lee.get(&format!("/api/projects/{}/pos", s.project)).await,
        lee.get(&format!("/api/pos/{}", po.po.id)).await,
        lee.get("/api/board").await,
        lee.post(&format!("/api/pos/{}/shipments", po.po.id), json!({"carrier": "UPS", "number": "1Z"})).await,
        lee.post("/api/receive", json!({"component_ids": [rug], "damaged": false, "note": ""})).await,
    ];
    for r in replies {
        let text = String::from_utf8(r.is(200).bytes).unwrap();
        assert!(!text.contains("7654321") && !text.contains("22962963") && !text.contains(&ack), "{text}");
    }
    let seen: PoDetail = lee.get(&format!("/api/pos/{}", po.po.id)).await.ok();
    assert!(seen.po.total.is_none() && seen.link.is_none() && seen.components[0].unit_cost.is_none());
    lee.get(&format!("/api/files/{ack}")).await.is(403);
}
