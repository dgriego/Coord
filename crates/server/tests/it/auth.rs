use crate::world::{PNG, World};
use coord_core::types::*;
use serde_json::json;

#[tokio::test]
async fn sign_up_sign_out_sign_in() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let me: Me = owner.get("/api/me").await.ok();
    assert_eq!((me.person.name.as_str(), me.studio.name.as_str()), ("Sam Rivera", "Example Studio"));
    owner.post("/api/logout", json!({})).await.is(204);
    owner.get("/api/me").await.is(401);

    let wrong = w.nobody().post("/api/login", json!({"email": "sam@example.com", "password": "not the password"})).await.is(422);
    let unknown = w.nobody().post("/api/login", json!({"email": "who@example.com", "password": "not the password"})).await.is(422);
    assert_eq!(wrong.bytes, unknown.bytes, "the answer doesn't say which emails exist");
    w.nobody().post("/api/login", json!({"email": " SAM@example.com", "password": "a long password"})).await.is(204);
}

#[tokio::test]
async fn guessing_passwords_is_slowed_down() {
    let w = World::new();
    w.owner("sam@example.com").await;
    for _ in 0..10 {
        w.nobody().post("/api/login", json!({"email": "sam@example.com", "password": "guess guess"})).await.is(422);
    }
    w.nobody().post("/api/login", json!({"email": "sam@example.com", "password": "a long password"})).await.is(429);
}

#[tokio::test]
async fn markup_is_hidden_from_people_who_cannot_see_costs() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let lee = w.teammate(&owner, "lee@example.com", false).await;
    assert!(owner.get("/api/me").await.ok::<Me>().studio.markup.is_some());
    assert!(lee.get("/api/me").await.ok::<Me>().studio.markup.is_none());
    let file: FileInfo = owner.upload("ack.png", PNG, true).await.ok();
    owner.get(&format!("/api/files/{}", file.id)).await.is(200);
    lee.get(&format!("/api/files/{}", file.id)).await.is(403);
}

#[tokio::test]
async fn an_invitation_works_once() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let invite: Invite = owner.post("/api/invites", json!({"name": "Jo", "title": "", "owner": false, "sees_costs": true})).await.ok();
    let token = invite.url.split_once('#').unwrap().1;
    let join = |email: &str| json!({"token": token, "name": "Jo", "email": email, "password": "a long password"});
    w.nobody().post("/api/join", join("sam@example.com")).await.is(422);
    w.nobody().post("/api/join", join("jo@example.com")).await.is(204);
    w.nobody().post("/api/join", join("jo2@example.com")).await.is(404);
}

#[tokio::test]
async fn removing_someone_signs_them_out_and_a_studio_keeps_an_owner() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let lee = w.teammate(&owner, "lee@example.com", false).await;
    let me: Me = lee.get("/api/me").await.ok();
    lee.patch(&format!("/api/people/{}", me.person.id), json!({"owner": true})).await.is(403);
    owner.patch(&format!("/api/people/{}", me.person.id), json!({"active": false})).await.is(200);
    lee.get("/api/me").await.is(401);
    let sam: Me = owner.get("/api/me").await.ok();
    owner.patch(&format!("/api/people/{}", sam.person.id), json!({"owner": false})).await.is(409);
}

#[tokio::test]
async fn studios_cannot_see_each_other_and_deleting_one_removes_everything() {
    let w = World::new();
    let a = w.owner("a@example.com").await;
    let b = w.owner("b@example.com").await;
    let file: FileInfo = a.upload("photo.png", PNG, false).await.ok();
    b.get(&format!("/api/files/{}", file.id)).await.is(404);
    a.upload("script.png", b"<script>alert(1)</script>", false).await.is(422);
    a.delete("/api/studio").await.is(204);
    a.get("/api/me").await.is(401);
    b.get("/api/me").await.is(200);
    w.nobody().post("/api/login", json!({"email": "a@example.com", "password": "a long password"})).await.is(422);
}

#[tokio::test]
async fn a_new_password_needs_the_old_one_and_signs_out_everywhere_else() {
    let w = World::new();
    let here = w.owner("sam@example.com").await;
    let login = |password: &'static str| { let w = &w; async move { w.nobody().post("/api/login", json!({"email": "sam@example.com", "password": password})).await } };
    let elsewhere = w.with(login("a long password").await.is(204).cookie);
    elsewhere.get("/api/me").await.is(200);

    let change = |current: &str, password: &str| json!({"current": current, "password": password});
    w.nobody().post("/api/password", change("a long password", "another long one")).await.is(401);
    here.post("/api/password", change("not the password", "another long one")).await.is(422);
    here.post("/api/password", change("a long password", "short")).await.is(422);
    elsewhere.get("/api/me").await.is(200);
    here.post("/api/password", change("a long password", "another long one")).await.is(204);

    here.get("/api/me").await.is(200);
    elsewhere.get("/api/me").await.is(401);
    login("a long password").await.is(422);
    login("another long one").await.is(204);
}
