//! Photos, types, deleting and clipping.
use super::at;
use crate::projects::{item, project, sql};
use crate::world::{As, PNG, World};
use axum::http::Method;
use coord_core::types::*;
use serde_json::json;

#[tokio::test]
async fn pictures_are_photos_the_client_may_see() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100).await;
    let id = |who: &As, name: &'static str, bytes: &'static [u8], private: bool| {
        let who = who.clone();
        async move { who.upload(name, bytes, private).await.ok::<FileInfo>().id }
    };
    let (photo, paperwork, pdf) = (id(&sam, "a.png", PNG, false).await, id(&sam, "b.png", PNG, true).await, id(&sam, "c.pdf", b"%PDF-1.7", false).await);
    let memo = |file: &str| sam.send(Method::PUT, "/api/items/x/memo/y", Some(json!({"file_id": file})));
    memo(&photo).await.is(404);
    for bad in [&paperwork, &pdf] {
        sam.patch(&at(&i), json!({"image": bad})).await.is(422);
        memo(bad).await.is(422);
    }
    assert_eq!(sam.patch(&at(&i), json!({"image": photo})).await.ok::<Item>().image, Some(photo));
    assert_eq!(sam.patch(&at(&i), json!({"image": ""})).await.ok::<Item>().image, None);
    sam.patch(&at(&i), json!({"source_url": "javascript://x/%0aalert(1)"})).await.is(422);
    sam.patch(&at(&i), json!({"specs": {"Depth": 38}})).await.is(422);
    let i: Item = sam.patch(&at(&i), json!({"specs": {"Depth": "38 in"}})).await.ok();
    assert_eq!(i.specs["Depth"], "38 in");
}

#[tokio::test]
async fn deleting_an_item() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let i = item(&sam, &h, "Sofa", 100).await;
    sql(&w, &format!("INSERT INTO proposals (id, project_id, version, status) VALUES ('d', '{0}', 1, 'draft'), ('s', '{0}', 2, 'sent');
        INSERT INTO proposal_lines (id, proposal_id, item_id, position) VALUES ('ld', 'd', '{1}', 0), ('ls', 's', '{1}', 0)", h.project.id, i.id)).await;
    sam.delete(&at(&i)).await.is(204);
    sam.get(&at(&i)).await.is(404);
    let left: Vec<String> = w.ctx.studio(&crate::access::studio_id(&w).await).unwrap().read(|c| Ok(c.prepare("SELECT id FROM proposal_lines")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)).await.unwrap();
    assert_eq!(left, ["ls"], "a draft forgets it, a sent proposal doesn't");
}

#[tokio::test]
async fn types_have_one_level_and_count_their_items() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let all: Vec<ItemType> = sam.post("/api/types", json!({"name": "Seating", "fields": ["Depth", " depth ", "", "Arm height"]})).await.ok();
    assert_eq!(all[0].fields, ["Depth", "Arm height"]);
    let seating = all[0].id.clone();
    let all: Vec<ItemType> = sam.post("/api/types", json!({"name": "Sofa", "parent_id": seating, "fields": []})).await.ok();
    let sofa = all.iter().find(|t| t.name == "Sofa").unwrap().id.clone();
    sam.post("/api/types", json!({"name": "Loveseat", "parent_id": sofa, "fields": []})).await.is(422);
    sam.patch(&format!("/api/types/{seating}"), json!({"name": "Seating", "parent_id": sofa, "fields": []})).await.is(422);
    let i = item(&sam, &h, "Sofa", 100).await;
    sam.patch(&at(&i), json!({"type_id": sofa})).await.is(200);
    sam.patch(&at(&i), json!({"type_id": "nothing"})).await.is(422);
    let all: Vec<ItemType> = sam.get("/api/types").await.ok();
    assert_eq!(all.iter().map(|t| t.used).collect::<Vec<_>>(), [0, 1]);
    let all: Vec<ItemType> = sam.delete(&format!("/api/types/{seating}")).await.ok();
    assert!(all.is_empty());
    assert_eq!(sam.get(&at(&i)).await.ok::<Item>().type_id, None);
}

#[tokio::test]
async fn clipping_refuses_private_addresses_and_says_nothing_about_them() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let clip = |url: &str| sam.post("/api/clip", json!({"url": url}));
    let same = clip("http://127.0.0.1/").await.is(422).bytes;
    for bad in ["http://169.254.169.254/latest/meta-data/", "http://localhost/", "http://[::1]/", "http://10.0.0.1/", "https://example.com:8443/", "ftp://example.com/"] {
        assert_eq!(clip(bad).await.is(422).bytes, same, "{bad}");
    }
    clip("not an address").await.is(422);
}
