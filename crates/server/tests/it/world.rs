//! A studio to test in, and people to send requests as.
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use coord::app::{App, Ctx};
use coord_core::types::*;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

pub struct World {
    pub ctx: Ctx,
    pub app: Router,
    _dir: tempfile::TempDir,
}

/// Someone with cookies: a teammate, or a client holding a link.
#[derive(Clone)]
pub struct As {
    app: Router,
    pub cookies: String,
}

pub struct Reply {
    pub status: StatusCode,
    pub bytes: Vec<u8>,
    pub cookie: Option<String>,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }
    #[track_caller]
    pub fn is(self, status: u16) -> Self {
        assert_eq!(self.status.as_u16(), status, "{}", String::from_utf8_lossy(&self.bytes));
        self
    }
    /// The body as one of the shared types. Fails the test unless the request worked.
    #[track_caller]
    pub fn ok<T: serde::de::DeserializeOwned>(self) -> T {
        assert!(self.status.is_success(), "{} {}", self.status, String::from_utf8_lossy(&self.bytes));
        serde_json::from_slice(&self.bytes).expect("the promised shape")
    }
}

impl As {
    pub async fn send(&self, method: Method, path: &str, body: Option<Value>) -> Reply {
        let mut req = Request::builder().method(method).uri(path).header("x-coord", "1").header(header::COOKIE, &self.cookies);
        if body.is_some() {
            req = req.header(header::CONTENT_TYPE, "application/json");
        }
        self.raw(req.body(body.map_or_else(Body::empty, |b| Body::from(b.to_string()))).unwrap()).await
    }
    pub async fn raw(&self, req: Request<Body>) -> Reply {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let cookie = res.headers().get(header::SET_COOKIE).map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
        Reply { status: res.status(), cookie, bytes: res.into_body().collect().await.unwrap().to_bytes().to_vec() }
    }
    pub async fn get(&self, path: &str) -> Reply {
        self.send(Method::GET, path, None).await
    }
    pub async fn post(&self, path: &str, body: Value) -> Reply {
        self.send(Method::POST, path, Some(body)).await
    }
    pub async fn patch(&self, path: &str, body: Value) -> Reply {
        self.send(Method::PATCH, path, Some(body)).await
    }
    pub async fn delete(&self, path: &str) -> Reply {
        self.send(Method::DELETE, path, None).await
    }
    pub async fn upload(&self, name: &str, bytes: &'static [u8], private: bool) -> Reply {
        let req = Request::builder().method(Method::POST).uri(format!("/api/files?name={name}&private={private}")).header("x-coord", "1").header(header::COOKIE, &self.cookies);
        self.raw(req.body(Body::from(bytes)).unwrap()).await
    }
}

impl World {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let ctx = App::open(dir.path().to_owned(), "http://coord.test".into(), Some("test secret".into())).unwrap();
        Self { app: coord::router(ctx.clone()), ctx, _dir: dir }
    }
    pub fn nobody(&self) -> As {
        As { app: self.app.clone(), cookies: String::new() }
    }
    pub fn with(&self, cookie: Option<String>) -> As {
        As { app: self.app.clone(), cookies: cookie.expect("a cookie") }
    }

    /// A new studio and its owner, "Sam".
    pub async fn owner(&self, email: &str) -> As {
        let r = self.nobody().post("/api/signup", json!({"studio_name": "Example Studio", "name": "Sam Rivera", "email": email, "password": "a long password", "tz": "America/Los_Angeles"})).await;
        self.with(r.is(204).cookie)
    }
    /// A teammate who isn't an owner, invited the way people are.
    pub async fn teammate(&self, owner: &As, email: &str, sees_costs: bool) -> As {
        let invite: Invite = owner.post("/api/invites", json!({"name": "Lee", "title": "Assistant", "owner": false, "sees_costs": sees_costs})).await.ok();
        let token = invite.url.split_once('#').unwrap().1;
        let r = self.nobody().post("/api/join", json!({"token": token, "name": "Lee Okafor", "email": email, "password": "a long password"})).await;
        self.with(r.is(204).cookie)
    }
    /// Opens a share link. Returns who is holding it and the link's id for the path.
    pub async fn holding(&self, link: &ShareLink) -> (As, Id) {
        let token = link.url.split_once('#').unwrap().1;
        let r = self.nobody().post("/api/public/open", json!({"token": token})).await.is(200);
        let id = r.json()["link_id"].as_str().unwrap().to_owned();
        (self.with(r.cookie), id)
    }
}

pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest of a picture";
