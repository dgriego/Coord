//! Every route, against everyone who shouldn't reach it. A new route is covered the moment it's added.
use crate::world::World;
use axum::http::Method;
use coord::access::Who;
use coord_core::types::LinkAudience;
use serde_json::json;

/// The path with something harmless in each slot. The guard answers before the handler looks.
fn fill(path: &str, link: &str) -> String {
    path.split('/').map(|s| if s == "{link}" { link } else if s.starts_with('{') { "nothing" } else { s }).collect::<Vec<_>>().join("/")
}

#[tokio::test]
async fn every_route_refuses_everyone_it_is_not_for() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let sees = w.teammate(&owner, "jo@example.com", true).await;
    let hidden = w.teammate(&owner, "lee@example.com", false).await;

    // A link of each kind, made directly: which project or PO it opens doesn't matter to the guard.
    let me: serde_json::Value = owner.get("/api/me").await.ok();
    assert!(me["person"]["owner"].as_bool().unwrap());
    let studio = studio_id(&w).await;
    let mut guests = vec![];
    for audience in LinkAudience::ALL {
        let link = coord::links::ensure(&w.ctx, &studio, *audience, &"target".to_owned()).await.unwrap();
        let (who, id) = w.holding(&link).await;
        guests.push((*audience, who, id));
    }

    let mut checked = 0;
    for r in coord::api(&w.ctx).routes {
        let body = (r.method != Method::GET).then(|| json!({}));
        let path = fill(r.path, "nolink");
        let mut refused = vec![];
        if r.who != Who::Anyone {
            refused.push(("nobody", w.nobody(), path.clone(), 401));
        }
        match r.who {
            Who::Anyone | Who::Member => {}
            Who::Costs => refused.push(("someone who can't see costs", hidden.clone(), path, 403)),
            Who::Owner => {
                refused.push(("someone who can't see costs", hidden.clone(), path.clone(), 403));
                refused.push(("someone who isn't an owner", sees.clone(), path, 403));
            }
            Who::Link(wanted) => {
                refused.push(("the owner without the link", owner.clone(), path, 401));
                for (audience, who, id) in guests.iter().filter(|g| g.0 != wanted) {
                    refused.push((audience.as_str(), who.clone(), fill(r.path, id), 403));
                }
            }
            Who::AnyLink => refused.push(("the owner without the link", owner.clone(), path, 401)),
        }
        if matches!(r.who, Who::Member | Who::Costs | Who::Owner) {
            for (audience, who, _) in &guests {
                refused.push((audience.as_str(), who.clone(), fill(r.path, "nolink"), 401));
            }
        }
        for (name, who, path, status) in refused {
            let got = who.send(r.method.clone(), &path, body.clone()).await.status.as_u16();
            assert_eq!(got, status, "{name} on {} {}", r.method, r.path);
            checked += 1;
        }
    }
    assert!(checked > 50, "the grid ran");
}

#[tokio::test]
async fn a_forged_request_from_another_site_is_refused() {
    let w = World::new();
    let owner = w.owner("sam@example.com").await;
    let req = axum::http::Request::builder().method(Method::DELETE).uri("/api/studio").header("cookie", &owner.cookies).body(axum::body::Body::empty()).unwrap();
    owner.raw(req).await.is(403);
    owner.get("/api/me").await.is(200);
}

#[tokio::test]
async fn a_link_stops_working_when_it_is_turned_off() {
    let w = World::new();
    w.owner("sam@example.com").await;
    let (studio, target) = (studio_id(&w).await, "p1".to_owned());
    let link = coord::links::ensure(&w.ctx, &studio, LinkAudience::Client, &target).await.unwrap();
    let (guest, id) = w.holding(&link).await;
    guest.get(&format!("/api/public/{id}/files/none")).await.is(404);
    coord::links::turn_off(&w.ctx, &studio, LinkAudience::Client, &target).await.unwrap();
    guest.get(&format!("/api/public/{id}/files/none")).await.is(401);
    let again = coord::links::ensure(&w.ctx, &studio, LinkAudience::Client, &target).await.unwrap();
    assert_ne!(again.url, link.url);
}

pub async fn studio_id(w: &World) -> String {
    w.ctx.control.read(|c| Ok(c.query_row("SELECT id FROM studios ORDER BY created LIMIT 1", [], |r| r.get(0))?)).await.unwrap()
}
