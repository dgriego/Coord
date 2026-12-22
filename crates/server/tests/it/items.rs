//! What an item is made of, costs and pays. Photos, types and clipping are in `catalog`.
mod catalog;

use crate::projects::{active, hub, item, item_in, order, project, sql, stage, vendor};
use crate::world::{PNG, World};
use axum::http::Method;
use coord_core::types::*;
use serde_json::{Value, json};

/// The components as the app sends them back, ready to change one thing.
fn parts(i: &Item) -> Value {
    json!(i.components.iter().map(|k| json!({"id": k.id, "name": k.name, "vendor_id": k.vendor_id, "qty": k.qty, "unit": k.unit, "unit_cost": k.unit_cost, "com": k.com, "ship_to": k.ship_to})).collect::<Vec<_>>())
}

fn at(i: &Item) -> String {
    format!("/api/items/{}", i.id)
}

/// Every place a cost, markup or margin could be, anywhere in the reply, is empty.
#[track_caller]
fn hides_costs(v: &Value, cost: &str) {
    fn look(v: &Value) {
        match v {
            Value::Object(o) => o.iter().for_each(|(k, v)| {
                assert!(!matches!(k.as_str(), "unit_cost" | "markup" | "margin" | "cost" | "costs" | "pricing") || v.is_null(), "{k} got out");
                look(v);
            }),
            Value::Array(a) => a.iter().for_each(look),
            _ => {}
        }
    }
    look(v);
    assert!(!v.to_string().contains(cost), "the cost itself got out");
}

#[tokio::test]
async fn the_price_is_cost_plus_markup_rounded_per_unit() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let mut b = item_in(&h.rooms[0].id, "Chairs", 10_250);
    b["components"][0]["qty"] = json!(4000);
    b["pricing"] = json!({"mode": "markup", "markup": 150_000});
    let i: Item = sam.post(&format!("/api/projects/{}/items", h.project.id), b).await.ok();
    let costs = i.costs.clone().unwrap();
    assert_eq!((i.price, costs.cost, costs.margin), (Cents(47_152), Cents(41_000), Cents(6152)), "$117.88 each, not $117.875");
    let i: Item = sam.patch(&at(&i), json!({"pricing": {"mode": "fixed", "price": 50_000}})).await.ok();
    assert_eq!((i.price, i.costs.unwrap().margin), (Cents(50_000), Cents(9000)));
}

#[tokio::test]
async fn someone_who_cannot_see_costs_never_receives_one() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let h = active(&w, &sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 777_123).await;
    let project = format!("/api/projects/{}", h.project.id);
    assert!(String::from_utf8(sam.get(&at(&i)).await.bytes).unwrap().contains("777123"), "the number is there to be found");
    sam.post(&format!("{}/clear", at(&i)), json!({})).await.is(200);
    stage(&w, &i.components[0].id, "received").await;

    let file: FileInfo = lee.upload("memo.png", PNG, false).await.ok();
    let room = json!({"room_id": h.rooms[1].id});
    let mut replies = vec![
        lee.get(&at(&i)).await, lee.get(&project).await, lee.get(&format!("{project}/install")).await, lee.get("/api/jump?q=sofa").await,
        lee.patch(&at(&i), json!({"name": "Sofa bed"})).await, lee.post(&format!("{}/copy", at(&i)), room).await,
        lee.send(Method::PUT, &format!("{}/memo/{}", at(&i), i.components[0].id), Some(json!({"file_id": file.id}))).await,
        lee.post(&format!("/api/rooms/{}/installed", h.rooms[0].id), json!({})).await,
    ];
    replies.push(lee.post(&format!("{project}/items"), item_in(&h.rooms[0].id, "Lamp", 777_123)).await);
    for r in replies {
        let r = r.is(200);
        hides_costs(&r.json(), "777123");
    }
    lee.post(&format!("{}/clear", at(&i)), json!({})).await.is(403);
}

#[tokio::test]
async fn someone_who_cannot_see_costs_cannot_change_or_reset_one() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let h = project(&sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100_000).await;
    sam.patch(&at(&i), json!({"pricing": {"mode": "markup", "markup": 300_000}})).await.is(200);

    // What Lee's app sends: costs are null, or a guess at one.
    for cost in [json!(null), json!(1)] {
        let mut list = parts(&i);
        list[0]["unit_cost"] = cost.clone();
        list[0]["name"] = json!("Frame");
        list.as_array_mut().unwrap().push(json!({"name": "Fabric", "qty": 2000, "unit": "yd", "unit_cost": cost, "com": true, "ship_to": ""}));
        let seen: Item = lee.patch(&at(&i), json!({"components": list, "pricing": {"mode": "fixed", "price": 1}})).await.ok();
        assert_eq!((seen.price, seen.components.len()), (Cents(130_000), 2));
        let real: Item = sam.get(&at(&i)).await.ok();
        assert_eq!((real.components[0].name.as_str(), real.components[0].unit_cost, real.components[1].unit_cost), ("Frame", Some(Cents(100_000)), Some(Cents(0))));
        assert!(matches!(real.costs.unwrap().pricing, Pricing::Markup { markup: Ppm(300_000) }));
        sam.patch(&at(&i), json!({"components": parts(&i)})).await.is(200);
    }

    // Their new item can't be used to work the markup out either.
    let mut mine = item_in(&h.rooms[0].id, "Lamp", 100_000);
    mine["pricing"] = json!({"mode": "markup", "markup": 0});
    let made: Item = lee.post(&format!("/api/projects/{}/items", h.project.id), mine).await.ok();
    assert_eq!(made.price, Cents(0));
    let real: Item = sam.get(&at(&made)).await.ok();
    assert!(matches!(real.costs.unwrap().pricing, Pricing::Markup { markup: Ppm(250_000) }), "the studio's usual markup");
}

#[tokio::test]
async fn a_missing_cost_is_left_as_it_was() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100_000).await;
    let mut list = parts(&i);
    list[0]["unit_cost"] = json!(null);
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    assert_eq!(i.components[0].unit_cost, Some(Cents(100_000)));
}

#[tokio::test]
async fn a_sent_order_locks_its_component() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let h = active(&w, &sam, "Oak").await;
    let (v, other) = (vendor(&sam, "Linen & Loom").await, vendor(&sam, "Someone Else").await);
    let i = item(&sam, &h, "Sofa", 100_000).await;
    let mut list = parts(&i);
    list[0]["vendor_id"] = json!(v.id);
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    order(&w, &h, &i.components[0].id, "OAK-01", "sent", &v.id).await;
    let i: Item = sam.get(&at(&i)).await.ok();
    assert!(i.components[0].locked);

    let change = |field: &str, to: Value| {
        let mut list = parts(&i);
        list[0][field] = to;
        json!({"components": list, "notes": "changed"})
    };
    for (field, to) in [("name", json!("Couch")), ("vendor_id", json!(other.id)), ("vendor_id", json!("")), ("qty", json!(2000)), ("unit", json!("yd")), ("unit_cost", json!(1))] {
        let r = sam.patch(&at(&i), change(field, to)).await.is(409);
        assert!(r.json()["message"].as_str().unwrap().contains("OAK-01"), "says which order");
    }
    let r = sam.patch(&at(&i), json!({"components": []})).await.is(409);
    assert!(r.json()["message"].as_str().unwrap().contains("OAK-01"));
    sam.delete(&at(&i)).await.is(409);
    assert_eq!(sam.get(&at(&i)).await.ok::<Item>().notes, "", "a refused edit saves nothing");

    // Everything else still works, and Lee isn't stopped by a cost they can't see.
    let mut list = parts(&i);
    list[0]["unit_cost"] = json!(null);
    list.as_array_mut().unwrap().push(json!({"name": "Legs", "qty": 1000, "unit": "ea", "com": false, "ship_to": ""}));
    let i: Item = lee.patch(&at(&i), json!({"components": list, "name": "Big sofa"})).await.ok();
    assert_eq!((i.name.as_str(), i.components.len()), ("Big sofa", 2));
}

#[tokio::test]
async fn a_draft_order_lets_go_of_a_part_that_no_longer_fits() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let (v, other) = (vendor(&sam, "Linen & Loom").await, vendor(&sam, "Someone Else").await);
    let i = item(&sam, &h, "Sofa", 100_000).await;
    let mut list = parts(&i);
    list[0]["vendor_id"] = json!(v.id);
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    order(&w, &h, &i.components[0].id, "draft-1", "draft", &v.id).await;
    let mut list = parts(&i);
    list[0]["qty"] = json!(2000);
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    assert_eq!(i.components[0].po_id.as_deref(), Some("draft-1"));
    let mut list = parts(&i);
    list[0]["vendor_id"] = json!(other.id);
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    assert_eq!(i.components[0].po_id, None);
    assert_eq!(hub(&sam, &h.project.id).await.orders, 0, "the empty draft is gone");
}

#[tokio::test]
async fn clearing_an_item_puts_its_parts_on_the_board_and_later_parts_follow() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let pending = project(&sam, "Elm").await;
    let early = item(&sam, &pending, "Sofa", 100).await;
    sam.post(&format!("{}/clear", at(&early)), json!({})).await.is(409);

    let h = active(&w, &sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100).await;
    assert_eq!((i.components[0].stage, i.journey), (None, Journey::Specified));
    let i: Item = sam.post(&format!("{}/clear", at(&i)), json!({})).await.ok();
    assert_eq!((i.components[0].stage, i.journey), (Some(OrderStage::ToOrder), Journey::Paid));
    let mut list = parts(&i);
    list.as_array_mut().unwrap().push(json!({"name": "Fabric", "qty": 2300, "unit": "yd", "unit_cost": 105, "com": true, "ship_to": "The workroom"}));
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    assert_eq!((i.components[1].stage, i.components[1].cfa), (Some(OrderStage::ToOrder), CfaStatus::Off));
}

#[tokio::test]
async fn components_keep_their_ids_and_order() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100).await;
    let kept = i.components[0].id.clone();
    let mut list = parts(&i);
    list.as_array_mut().unwrap().insert(0, json!({"name": "Fabric", "qty": 1000, "unit": "", "unit_cost": 5, "com": true, "ship_to": ""}));
    let i: Item = sam.patch(&at(&i), json!({"components": list})).await.ok();
    assert_eq!((i.components[0].name.as_str(), i.components[0].unit.as_str(), &i.components[1].id), ("Fabric", "ea", &kept));
    let mut twice = parts(&i);
    twice[0]["id"] = json!(kept);
    sam.patch(&at(&i), json!({"components": twice})).await.is(422);
    // A part of another item can't be taken by naming its id.
    let other = item(&sam, &h, "Lamp", 100).await;
    sam.patch(&at(&other), json!({"components": parts(&i)})).await.is(422);
    let mut none = parts(&i);
    none[0]["qty"] = json!(0);
    sam.patch(&at(&i), json!({"components": none})).await.is(422);
}

#[tokio::test]
async fn a_copy_starts_over() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100_000).await;
    sam.post(&format!("{}/clear", at(&i)), json!({})).await.is(200);
    sql(&w, "UPDATE items SET client = 'paid', freight = 500, freight_actual = 900").await;
    let c: Item = sam.post(&format!("{}/copy", at(&i)), json!({"room_id": h.rooms[1].id})).await.ok();
    assert_eq!((c.name.as_str(), &c.room_id, c.client, c.journey, c.price, c.freight, c.freight_actual), ("Sofa", &h.rooms[1].id, ClientState::None, Journey::Specified, Cents(125_000), Cents(500), None));
    assert_eq!((c.components[0].stage, c.components[0].unit_cost), (None, Some(Cents(100_000))));
    assert_ne!(c.components[0].id, i.components[0].id);
}

#[tokio::test]
async fn items_move_between_rooms_and_places() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let (a, b) = (item(&sam, &h, "A", 1).await, item(&sam, &h, "B", 1).await);
    let names = async || hub(&sam, &h.project.id).await.items.into_iter().map(|i| i.name).collect::<Vec<_>>();
    sam.patch(&at(&b), json!({"position": 0})).await.is(200);
    assert_eq!(names().await, ["B", "A"]);
    sam.patch(&at(&b), json!({"room_id": h.rooms[1].id})).await.is(200);
    assert_eq!(names().await, ["A", "B"]);
    let elsewhere = project(&sam, "Elm").await;
    sam.patch(&at(&a), json!({"room_id": elsewhere.rooms[0].id})).await.is(422);
    sam.post(&format!("/api/projects/{}/items", h.project.id), item_in(&elsewhere.rooms[0].id, "C", 1)).await.is(422);
}

#[tokio::test]
async fn new_freight_needs_a_new_decision_and_invoiced_freight_is_settled() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100).await;
    let save = async |b: Value| sam.patch(&at(&i), b).await.ok::<Item>();
    assert_eq!(save(json!({"freight": 80_000, "freight_actual": 84_500})).await.freight_decision, None);
    assert_eq!(save(json!({"freight_decision": "bill"})).await.freight_decision, Some(FreightDecision::Bill));
    assert_eq!(save(json!({"freight_actual": 84_500})).await.freight_decision, Some(FreightDecision::Bill), "nothing changed");
    assert_eq!(save(json!({"freight_actual": 90_000})).await.freight_decision, None);
    save(json!({"freight_decision": "bill"})).await;
    sql(&w, &format!("INSERT INTO invoices (id, project_id, number, created) VALUES ('inv', '{}', 1, 1); UPDATE items SET freight_invoice = 'inv'", h.project.id)).await;
    sam.patch(&at(&i), json!({"freight_actual": 95_000})).await.is(409);
    sam.patch(&at(&i), json!({"freight_decision": "absorb"})).await.is(409);
    sam.patch(&at(&i), json!({"freight_actual": 90_000, "notes": "ok"})).await.is(200);
}

#[tokio::test]
async fn undoing_a_delete_brings_back_costs_the_person_cannot_see() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let h = project(&sam, "Oak").await;
    let before: Item = sam.post(&format!("/api/projects/{}/items", h.project.id), item_in(&h.rooms[0].id, "Chair", 98_765)).await.ok();
    let restore = |id: &Id| format!("/api/trash/{id}/restore");

    lee.delete(&at(&before)).await.is(204);
    sam.get(&at(&before)).await.is(404);
    let next_door = w.owner("kim@example.com").await;
    next_door.post(&restore(&before.id), json!({})).await.is(409);
    w.nobody().post(&restore(&before.id), json!({})).await.is(401);
    hides_costs(&lee.post(&restore(&before.id), json!({})).await.is(200).json(), "98765");
    assert_eq!(json!(sam.get(&at(&before)).await.ok::<Item>()), json!(before));
    lee.post(&restore(&before.id), json!({})).await.is(409);

    let part = &before.components[0].id;
    lee.patch(&at(&before), json!({"components": []})).await.is(200);
    assert!(sam.get(&at(&before)).await.ok::<Item>().components.is_empty());
    lee.post(&restore(part), json!({})).await.is(200);
    assert_eq!(json!(sam.get(&at(&before)).await.ok::<Item>()), json!(before));

    // A part can't come back to an item that's gone.
    lee.patch(&at(&before), json!({"components": []})).await.is(200);
    lee.delete(&at(&before)).await.is(204);
    lee.post(&restore(part), json!({})).await.is(409);
}
