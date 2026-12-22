//! A studio with one active project to order for. Everything other files own is written straight to
//! the database, so these tests only fail for their own reasons.
use crate::access::studio_id;
use crate::world::{As, PNG, World};
use coord::db::{Db, new_id};
use coord::model::{clear_to_order, column_for};
use coord_core::types::*;
use rusqlite::params;
use serde_json::json;

pub struct Studio {
    pub w: World,
    pub owner: As,
    pub id: Id,
    pub project: Id,
    pub room: Id,
}

/// A part to order: name, vendor, quantity in thousandths, unit cost in cents.
pub struct Part<'a> { pub name: &'a str, pub vendor: Option<&'a Id>, pub qty: i64, pub cost: i64, pub com: bool, pub ship_to: &'a str }

pub fn part<'a>(name: &'a str, vendor: &'a Id, qty: i64, cost: i64) -> Part<'a> {
    Part { name, vendor: Some(vendor), qty, cost, com: false, ship_to: "" }
}

impl Studio {
    /// Tax is 8.25%. The project is "Hollis House", code HILL, for "The Hollis family".
    pub async fn new() -> Self {
        let w = World::new();
        let owner = w.owner("sam@example.com").await;
        let id = studio_id(&w).await;
        let s = Self { project: new_id(), room: new_id(), w, owner, id };
        s.add_project(&s.project, &s.room, "Hollis House", "HILL", "The Hollis family");
        s.run("UPDATE studio SET ship_to = 'Receiver, 9 Dock Rd', address = '1 Studio St', pay_instructions = 'Wire to Example Bank'");
        s
    }
    pub fn db(&self) -> Db {
        self.w.ctx.studio(&self.id).unwrap()
    }
    pub fn run(&self, sql: &str) {
        self.db().write_now(|c| Ok(c.execute_batch(sql)?)).unwrap();
    }
    pub fn count(&self, sql: &str) -> i64 {
        self.db().write_now(|c| Ok(c.query_row(sql, [], |r| r.get(0))?)).unwrap()
    }
    pub fn text(&self, sql: &str) -> String {
        self.db().write_now(|c| Ok(c.query_row(sql, [], |r| r.get::<_, Option<String>>(0))?)).unwrap().unwrap_or_default()
    }

    pub fn add_project(&self, id: &Id, room: &Id, name: &str, code: &str, client: &str) {
        self.db().write_now(|c| {
            c.execute("INSERT INTO projects (id, name, code, color, status, client_name, tax, created) VALUES (?, ?, ?, '#3559c7', 'active', ?, 82500, 0)", (id, name, code, client))?;
            Ok(c.execute("INSERT INTO rooms (id, project_id, name, position) VALUES (?, ?, 'Living room', 0)", (room, id))?)
        }).unwrap();
    }
    pub fn vendor(&self, name: &str) -> Id {
        let id = new_id();
        self.db().write_now(|c| Ok(c.execute("INSERT INTO vendors (id, name) VALUES (?, ?)", (&id, name))?)).unwrap();
        id
    }
    /// An item at a fixed price. Its parts keep the order they're given in.
    pub fn item(&self, name: &str, price: i64, freight: i64, parts: &[Part]) -> Id {
        self.item_in(&self.project, &self.room, name, price, freight, parts)
    }
    pub fn item_in(&self, project: &Id, room: &Id, name: &str, price: i64, freight: i64, parts: &[Part]) -> Id {
        let id = new_id();
        self.db().write_now(|c| {
            c.execute(
                "INSERT INTO items (id, project_id, room_id, name, color, fixed_price, freight, position, created) SELECT ?1, ?2, ?3, ?4, '#aabbcc', ?5, ?6, COUNT(*), 0 FROM items",
                (&id, project, room, name, price, freight),
            )?;
            for (i, p) in parts.iter().enumerate() {
                c.execute(
                    "INSERT INTO components (id, item_id, vendor_id, name, qty, unit_cost, com, ship_to, position) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                    params![new_id(), id, p.vendor, p.name, p.qty, p.cost, p.com, p.ship_to, i],
                )?;
            }
            Ok(())
        }).unwrap();
        id
    }
    pub fn clear(&self, items: &[&Id]) {
        let ids: Vec<Id> = items.iter().map(|i| (*i).clone()).collect();
        self.db().write_now(|c| clear_to_order(c, &ids)).unwrap();
    }
    pub fn component(&self, name: &str) -> Id {
        self.text(&format!("SELECT id FROM components WHERE name = '{name}'"))
    }
    pub fn column(&self, stage: OrderStage) -> Id {
        self.db().write_now(|c| column_for(c, stage)).unwrap()
    }
    pub async fn photo(&self) -> Id {
        self.owner.upload("photo.png", PNG, false).await.ok::<FileInfo>().id
    }

    /// A proposal for these items, sent.
    pub async fn proposed(&self, items: &[&Id]) -> Proposal {
        let p: Proposal = self.owner.post(&format!("/api/projects/{}/proposals", self.project), json!({"item_ids": items})).await.ok();
        let sent = self.owner.post(&format!("/api/proposals/{}/send", p.id), json!({})).await.is(200).json();
        serde_json::from_value(sent["proposal"].clone()).unwrap()
    }
    /// The client, on their page.
    pub async fn client(&self) -> Outside {
        self.outside("client", &self.project).await
    }
    pub async fn outside(&self, audience: &str, target: &Id) -> Outside {
        let link: ShareLink = self.owner.post(&format!("/api/links/{audience}/{target}"), json!({})).await.ok();
        let (who, id) = self.w.holding(&link).await;
        Outside { who, base: format!("/api/public/{id}") }
    }
    /// Drafts for everything ready, each sent. By vendor name.
    pub async fn ordered(&self) -> Vec<PoDetail> {
        let drafts: Vec<Po> = self.owner.post(&format!("/api/projects/{}/pos", self.project), json!({"component_ids": []})).await.ok();
        let mut out = vec![];
        for po in drafts {
            out.push(self.owner.post(&format!("/api/pos/{}/send", po.id), json!({})).await.ok::<PoDetail>());
        }
        out.sort_by(|a, b| a.po.vendor_name.cmp(&b.po.vendor_name));
        out
    }
    pub async fn po(&self, id: &Id) -> PoDetail {
        self.owner.get(&format!("/api/pos/{id}")).await.ok()
    }
    pub async fn advance(&self, component: &Id, stage: OrderStage) -> crate::world::Reply {
        self.owner.post(&format!("/api/components/{component}/move"), json!({"column_id": self.column(stage)})).await
    }
}

/// Someone outside and where their link goes.
pub struct Outside { pub who: As, pub base: String }

impl Outside {
    pub async fn get(&self, path: &str) -> crate::world::Reply {
        self.who.get(&format!("{}{path}", self.base)).await
    }
    pub async fn post(&self, path: &str, body: serde_json::Value) -> crate::world::Reply {
        self.who.post(&format!("{}{path}", self.base), body).await
    }
    pub async fn upload(&self, path: &str, bytes: &'static [u8]) -> crate::world::Reply {
        let req = axum::http::Request::builder().method("POST").uri(format!("{}{path}", self.base)).header("x-coord", "1").header("cookie", &self.who.cookies);
        self.who.raw(req.body(axum::body::Body::from(bytes)).unwrap()).await
    }
    pub async fn home(&self) -> PortalHome {
        self.get("/home").await.ok()
    }
    pub async fn say(&self, line: &Id, decision: &str, comment: &str) -> PortalHome {
        self.post(&format!("/lines/{line}"), json!({"decision": decision, "comment": comment})).await.ok()
    }
    /// Yes to every line of the newest proposal, then signed.
    pub async fn agree(&self) -> PortalHome {
        let p = self.home().await.proposals.remove(0);
        for l in &p.lines {
            self.say(&l.id, "approved", "").await;
        }
        self.post(&format!("/proposals/{}/sign", p.id), json!({"name": "Dana Hollis"})).await.ok()
    }
}
