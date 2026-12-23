use crate::access::studio_id;
use crate::world::{As, World};
use coord_core::types::*;
use serde_json::{Value, json};

/// Runs SQL in the first studio, for states another part of the product creates.
pub async fn sql(w: &World, text: &str) {
    let text = text.to_owned();
    w.ctx.studio(&studio_id(w).await).unwrap().write(move |c| Ok(c.execute_batch(&text)?)).await.unwrap();
}

pub fn project_in(name: &str) -> Value {
    json!({"name": name, "client_name": "The Hollis family", "client_email": "", "address": "", "team": [], "rooms": ["Living room", "Study"]})
}

pub async fn project(who: &As, name: &str) -> Hub {
    let made: Created = who.post("/api/projects", project_in(name)).await.ok();
    hub(who, &made.id).await
}

pub async fn hub(who: &As, id: &str) -> Hub {
    who.get(&format!("/api/projects/{id}")).await.ok()
}

/// A project past onboarding, so things can be ordered and time can be billed.
pub async fn active(w: &World, who: &As, name: &str) -> Hub {
    let id = project(who, name).await.project.id;
    sql(w, &format!("UPDATE projects SET status = 'active', contract_status = 'signed', upfront_waived = 1 WHERE id = '{id}'")).await;
    hub(who, &id).await
}

/// An item with one part from no vendor in particular, at this cost.
pub fn item_in(room: &str, name: &str, cost: i64) -> Value {
    json!({"room_id": room, "name": name, "components": [{"name": name, "qty": 1000, "unit": "ea", "unit_cost": cost, "com": false, "ship_to": ""}]})
}

pub async fn item(who: &As, h: &Hub, name: &str, cost: i64) -> Item {
    who.post(&format!("/api/projects/{}/items", h.project.id), item_in(&h.rooms[0].id, name, cost)).await.ok()
}

/// Puts a component on an order, as the orders screen would.
pub async fn order(w: &World, h: &Hub, component: &str, code: &str, status: &str, vendor: &str) {
    let (project, sent) = (&h.project.id, if status == "draft" { "NULL" } else { "1" });
    sql(w, &format!("INSERT INTO pos (id, project_id, vendor_id, code, status, created, sent) VALUES ('{code}', '{project}', '{vendor}', '{code}', '{status}', 1, {sent}); UPDATE components SET po_id = '{code}' WHERE id = '{component}'")).await;
}

pub async fn stage(w: &World, component: &str, stage: &str) {
    sql(w, &format!("UPDATE components SET column_id = (SELECT id FROM board_columns WHERE stage = '{stage}' AND builtin) WHERE id = '{component}'")).await;
}

pub async fn vendor(who: &As, name: &str) -> Vendor {
    who.post("/api/vendors", json!({"name": name})).await.ok()
}

#[tokio::test]
async fn a_new_project_starts_pending_with_the_studios_defaults() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    sam.patch("/api/studio", json!({"tax": 82500, "upfront_default": 450_000})).await.is(200);
    let h = project(&sam, "The Hillside House").await;
    assert_eq!((h.project.code.as_str(), h.project.status, h.project.pinned, h.project.tax), ("HILL", ProjectStatus::Pending, true, Ppm(82_500)));
    assert_eq!((h.project.rate, h.project.budget), (None, None));
    assert_eq!(h.rooms.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Living room", "Study"]);
    assert_eq!(h.activity[0].text, "started The Hillside House");
    assert_eq!(project(&sam, "Hill Street").await.project.code, "HILL2");
    assert_eq!(project(&sam, "Hillcrest").await.project.code, "HILL3");
    assert_eq!(project(&sam, "Дом").await.project.code, "JOB");

    let mut typed = project_in("Another");
    typed["code"] = json!("hill");
    assert_eq!(sam.post("/api/projects", typed.clone()).await.is(422).json()["field"], "code");
    typed["code"] = json!("HI-1");
    sam.post("/api/projects", typed.clone()).await.is(422);
    typed["code"] = json!("oak");
    typed["team"] = json!(["someone else"]);
    assert_eq!(sam.post("/api/projects", typed).await.is(422).json()["field"], "team");
}

#[tokio::test]
async fn a_house_has_a_style_and_a_color() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    assert_eq!(project(&sam, "Oak").await.project.house, HouseStyle::Cottage);
    let picked = |house: &str| { let mut p = project_in("Elm"); p["house"] = json!(house); p["color"] = json!("#4F7CAC"); p };
    let id = sam.post("/api/projects", picked("a_frame")).await.ok::<Created>().id;
    let elm = hub(&sam, &id).await.project;
    assert_eq!((elm.house, elm.color.as_str()), (HouseStyle::AFrame, "#4f7cac"));
    sam.post("/api/projects", picked("castle")).await.is(422);

    // Changing one leaves the other, and the neighborhood sees it.
    sam.patch(&format!("/api/projects/{id}"), json!({"house": "tudor"})).await.is(200);
    let card = sam.get("/api/projects").await.ok::<Vec<ProjectCard>>().into_iter().find(|p| p.id == id).unwrap();
    assert_eq!((card.house, card.color.as_str()), (HouseStyle::Tudor, "#4f7cac"));
}

#[tokio::test]
async fn the_list_is_pinned_first_and_archived_projects_are_apart() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let (oak, elm) = (project(&sam, "Oak").await.project.id, project(&sam, "Elm").await.project.id);
    sam.patch(&format!("/api/projects/{elm}"), json!({"pinned": false})).await.is(200);
    let names = |cards: Vec<ProjectCard>| cards.into_iter().map(|c| (c.name, c.pinned)).collect::<Vec<_>>();
    assert_eq!(names(sam.get("/api/projects").await.ok()), [("Oak".into(), true), ("Elm".into(), false)]);
    assert_eq!(names(lee.get("/api/projects").await.ok()), [("Elm".into(), false), ("Oak".into(), false)], "pins are personal");

    sam.patch(&format!("/api/projects/{oak}"), json!({"archived": true})).await.is(200);
    assert_eq!(names(sam.get("/api/projects").await.ok()), [("Elm".into(), false)]);
    assert_eq!(names(sam.get("/api/projects?archived=1").await.ok()), [("Oak".into(), true)]);
    let back: Project = sam.patch(&format!("/api/projects/{oak}"), json!({"archived": false})).await.ok();
    assert_eq!(back.status, ProjectStatus::Pending, "it was never signed");
}

#[tokio::test]
async fn an_archived_active_project_comes_back_active() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let id = active(&w, &sam, "Oak").await.project.id;
    sam.patch(&format!("/api/projects/{id}"), json!({"archived": true})).await.is(200);
    assert_eq!(sam.patch(&format!("/api/projects/{id}"), json!({"archived": false})).await.ok::<Project>().status, ProjectStatus::Active);
}

#[tokio::test]
async fn editing_a_project() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let me: Me = sam.get("/api/me").await.ok();
    let id = project(&sam, "Oak").await.project.id;
    let at = format!("/api/projects/{id}");
    let p: Project = sam.patch(&at, json!({"lead": me.person.id, "team": [me.person.id], "install_date": "2027-03-01", "client_phone": "555"})).await.ok();
    assert_eq!((p.lead.as_ref(), p.team.as_slice(), p.install_date.as_deref()), (Some(&me.person.id), std::slice::from_ref(&me.person.id), Some("2027-03-01")));
    let p: Project = sam.patch(&at, json!({"lead": "", "install_date": "", "team": []})).await.ok();
    assert_eq!((p.lead, p.team.len(), p.install_date, p.client_phone.as_str()), (None, 0, None, "555"));
    sam.patch(&at, json!({"install_date": "soon"})).await.is(422);
    sam.patch(&at, json!({"rate": 15000})).await.is(409);
    sam.patch(&at, json!({"budget": 3600})).await.is(409);
    sql(&w, "UPDATE projects SET status = 'active'").await;
    let p: Project = sam.patch(&at, json!({"rate": 15000, "budget": 3600})).await.ok();
    assert_eq!((p.rate, p.budget), (Some(Cents(15_000)), Some(Secs(3600))));
    sam.patch(&at, json!({"rate": -1})).await.is(422);
}

#[tokio::test]
async fn a_sent_order_locks_the_code_and_keeps_the_project() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let at = format!("/api/projects/{}", h.project.id);
    assert_eq!(sam.patch(&at, json!({"code": "OAKS"})).await.ok::<Project>().code, "OAKS");
    let (v, sofa) = (vendor(&sam, "Linen & Loom").await, item(&sam, &h, "Sofa", 100).await);
    order(&w, &h, &sofa.components[0].id, "OAKS-01", "sent", &v.id).await;
    sam.patch(&at, json!({"code": "OAK"})).await.is(409);
    sam.patch(&at, json!({"code": "OAKS", "name": "Oak House"})).await.is(200);
    sam.delete(&at).await.is(409);
}

#[tokio::test]
async fn deleting_a_project_takes_everything_with_it_unless_money_moved() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    item(&sam, &h, "Sofa", 100).await;
    let at = format!("/api/projects/{}", h.project.id);
    sam.post(&format!("{at}/notes"), json!({"text": "Gate code is in the binder"})).await.is(204);
    let link: ShareLink = sam.post(&format!("/api/links/client/{}", h.project.id), json!({})).await.ok();
    let (client, id) = w.holding(&link).await;
    sql(&w, &format!("INSERT INTO payments VALUES ('pay', '{0}', 'upfront', '{0}', 100, '', '2026-01-01')", h.project.id)).await;
    sam.delete(&at).await.is(409);
    sql(&w, "DELETE FROM payments").await;
    sam.delete(&at).await.is(204);
    sam.get(&at).await.is(404);
    client.get(&format!("/api/public/{id}/files/none")).await.is(401);
}

#[tokio::test]
async fn rooms_can_be_added_ordered_and_removed() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let at = format!("/api/projects/{}/rooms", h.project.id);
    let den: Created = sam.post(&at, json!({"name": "Den", "budget": 500_000})).await.ok();
    sam.patch(&format!("/api/rooms/{}", den.id), json!({"position": 0})).await.is(204);
    let names = |h: Hub| h.rooms.into_iter().map(|r| r.name).collect::<Vec<_>>();
    assert_eq!(names(hub(&sam, &h.project.id).await), ["Den", "Living room", "Study"]);
    sam.patch(&format!("/api/rooms/{}", den.id), json!({"position": 99, "name": "Snug"})).await.is(204);
    assert_eq!(names(hub(&sam, &h.project.id).await), ["Living room", "Study", "Snug"]);
    item(&sam, &h, "Sofa", 100).await;
    sam.delete(&format!("/api/rooms/{}", h.rooms[0].id)).await.is(409);
    sam.delete(&format!("/api/rooms/{}", den.id)).await.is(204);
    sam.post("/api/projects/none/rooms", json!({"name": "Den"})).await.is(404);
}

#[tokio::test]
async fn room_money_adds_up_what_the_client_pays_by_how_far_they_said_yes() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    // Markup is 25%: these are $125, $250, $375, $500 and $625 to the client.
    for (name, cost, client) in [("A", 10_000, "none"), ("B", 20_000, "proposed"), ("C", 30_000, "approved"), ("D", 40_000, "paid"), ("E", 50_000, "declined")] {
        let i = item(&sam, &h, name, cost).await;
        sql(&w, &format!("UPDATE items SET client = '{client}' WHERE id = '{}'", i.id)).await;
    }
    let money = |h: &Hub| (h.rooms[0].money.planned, h.rooms[0].money.approved, h.rooms[0].money.paid);
    let now = hub(&sam, &h.project.id).await;
    assert_eq!(money(&now), (Cents(125_000), Cents(87_500), Cents(50_000)));
    let a = &now.items.iter().find(|i| i.name == "A").unwrap().id;
    sam.post(&format!("/api/items/{a}/clear"), json!({})).await.is(200);
    assert_eq!(money(&hub(&sam, &h.project.id).await), (Cents(125_000), Cents(100_000), Cents(62_500)), "cleared by hand counts as paid");
}

#[tokio::test]
async fn install_day_installs_what_arrived_whole() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let (sofa, lamp) = (item(&sam, &h, "Sofa", 100).await, item(&sam, &h, "Lamp", 100).await);
    let at = format!("/api/rooms/{}/installed", h.rooms[0].id);
    sam.post(&at, json!({})).await.is(409);
    stage(&w, &sofa.components[0].id, "received").await;
    stage(&w, &lamp.components[0].id, "received").await;
    sql(&w, &format!("UPDATE components SET damaged = 1 WHERE id = '{}'", lamp.components[0].id)).await;
    let items: Vec<Item> = sam.post(&at, json!({})).await.ok();
    let is = |name: &str, items: &[Item]| items.iter().find(|i| i.name == name).unwrap().journey;
    assert_eq!((is("Sofa", &items), is("Lamp", &items)), (Journey::Installed, Journey::Received));
    sql(&w, "UPDATE components SET damaged = 0").await;
    let items: Vec<Item> = sam.post(&at, json!({})).await.ok();
    assert_eq!(is("Lamp", &items), Journey::Installed);
    assert_eq!(hub(&sam, &h.project.id).await.activity[0].text, "finished installing Living room");
}

#[tokio::test]
async fn the_install_plan_lists_what_is_not_in_yet_riskiest_first() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = active(&w, &sam, "Oak").await;
    let v = vendor(&sam, "Linen & Loom").await;
    let at = format!("/api/projects/{}", h.project.id);
    sam.patch(&at, json!({"install_date": "2099-12-15"})).await.is(200);
    for (name, code, eta, at_stage) in [("Early", "OAK-01", "2099-12-10", "sent"), ("Late", "OAK-02", "2099-12-20", "shipped"), ("Here", "OAK-03", "2099-12-01", "received"), ("Done", "OAK-04", "2099-12-01", "installed")] {
        let i = item(&sam, &h, name, 100).await;
        order(&w, &h, &i.components[0].id, code, "sent", &v.id).await;
        stage(&w, &i.components[0].id, at_stage).await;
        sql(&w, &format!("UPDATE pos SET eta = '{eta}' WHERE id = '{code}'")).await;
    }
    let cleared = item(&sam, &h, "Cleared", 100).await;
    sam.post(&format!("/api/items/{}/clear", cleared.id), json!({})).await.is(200);
    item(&sam, &h, "Only an idea", 100).await;
    let plan: InstallPlan = sam.get(&format!("{at}/install")).await.ok();
    let got: Vec<_> = plan.lines.iter().map(|l| (l.name.as_str(), l.state)).collect();
    assert_eq!(got, [("Late", InstallState::AtRisk), ("Cleared", InstallState::NotOrdered), ("Early", InstallState::OnTheWay), ("Here", InstallState::Ready)]);
    assert_eq!(plan.lines[0].why, "Arrives Dec 20, 2099, five days after install");
    // A tracking date is newer news than the order's.
    sql(&w, "INSERT INTO shipments VALUES ('s', 'OAK-02', 'UPS', '1', NULL, '2099-12-12', '')").await;
    let plan: InstallPlan = sam.get(&format!("{at}/install")).await.ok();
    assert_eq!(plan.lines.iter().find(|l| l.name == "Late").unwrap().state, InstallState::OnTheWay);
}

#[tokio::test]
async fn jumping_finds_things_by_name_and_takes_symbols_literally() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak House").await;
    project(&sam, "Elm").await;
    vendor(&sam, "Red Oak Mill").await;
    item(&sam, &h, "Oak table", 100).await;
    item(&sam, &h, "100% wool rug", 100).await;
    let jump = async |q: &str| sam.get(&format!("/api/jump?q={q}")).await.ok::<Vec<JumpHit>>().into_iter().map(|h| h.label).collect::<Vec<_>>();
    assert_eq!(jump("oak").await, ["Oak House", "Oak table", "Red Oak Mill"]);
    let elm = sam.get("/api/jump?q=elm").await.ok::<Vec<JumpHit>>().remove(0).target.replace("project:", "");
    for name in ["Lighting", "Door schedule"] { sam.post(&format!("/api/projects/{elm}/schedules"), json!({ "name": name, "prefix": "L" })).await.ok::<Schedule>(); }
    assert_eq!(jump("light").await, ["Lighting schedule"]);
    assert_eq!(jump("schedule").await, ["Door schedule", "Lighting schedule"], "asking for schedules finds every one");
    assert_eq!(jump("%25").await, ["100% wool rug"]);
    assert_eq!(jump("_").await, Vec::<String>::new());
    assert_eq!(jump("").await, ["Oak House", "Elm"], "the project touched last comes first");
    for n in 0..25 {
        item(&sam, &h, &format!("Chair {n}"), 100).await;
    }
    assert_eq!(jump("chair").await.len(), 20);
}

#[tokio::test]
async fn notes_and_vendors() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let at = format!("/api/projects/{}/notes", h.project.id);
    sam.post(&at, json!({"text": "  "})).await.is(422);
    sam.post(&at, json!({"text": "Dog bites"})).await.is(204);
    let note = hub(&sam, &h.project.id).await.notes.remove(0);
    sam.delete(&format!("/api/notes/{}", note.id)).await.is(204);
    assert!(hub(&sam, &h.project.id).await.notes.is_empty());

    let v: Vendor = sam.post("/api/vendors", json!({"name": "Linen & Loom", "website": "loom.example"})).await.ok();
    assert_eq!((v.website.as_str(), v.open_orders, v.ack_days), ("https://loom.example", 0, None));
    sam.post("/api/vendors", json!({"name": "linen & loom"})).await.is(422);
    sam.patch(&format!("/api/vendors/{}", v.id), json!({"website": "javascript:alert(1)//"})).await.is(422);
    sam.patch(&format!("/api/vendors/{}", v.id), json!({"name": "LINEN & LOOM", "account": "A-1"})).await.is(200);
    let (a, b) = (item(&sam, &h, "Sofa", 1).await, item(&sam, &h, "Lamp", 1).await);
    order(&w, &h, &a.components[0].id, "OAK-01", "acknowledged", &v.id).await;
    order(&w, &h, &b.components[0].id, "OAK-02", "sent", &v.id).await;
    sql(&w, "UPDATE pos SET acknowledged = sent + 86400 * 2 WHERE id = 'OAK-01'").await;
    let read = async || sam.get(&format!("/api/vendors/{}", v.id)).await.ok::<Vendor>();
    assert_eq!((read().await.open_orders, read().await.ack_days), (2, None), "one answer isn't a habit");
    sql(&w, "UPDATE pos SET acknowledged = sent + 86400 * 5 WHERE id = 'OAK-02'").await;
    assert_eq!(read().await.ack_days, Some(4));
    sam.delete(&format!("/api/vendors/{}", v.id)).await.is(409);
    let unused = vendor(&sam, "Nobody").await;
    sam.delete(&format!("/api/vendors/{}", unused.id)).await.is(204);
}
