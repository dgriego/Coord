//! Small steps the sample studio is built from: each does something real, then moves it into the past.
use crate::app::Ctx;
use crate::db::{new_id, now, today};
use crate::error::{Fail, Res};
use crate::model::By;
use crate::routes::{onboarding, ordering, proposals, receiving, signing};
use coord_core::money::billable;
use coord_core::types::*;
use jiff::ToSpan;
use rusqlite::Transaction;
use std::cell::Cell;

pub struct Seed<'a> { pub c: &'a Transaction<'a>, ctx: &'a Ctx, studio: &'a Id, pub people: &'a [Id; 3], today: jiff::civil::Date, last: Cell<i64> }

pub const NAMES: [&str; 3] = ["Sam Rivera", "Jo Park", "Lee Okafor"];
pub const SAM: usize = 0;
pub const JO: usize = 1;
pub const LEE: usize = 2;

pub struct Part<'a> { pub name: &'a str, pub vendor: &'a Id, pub cost: i64, pub qty: i64, pub unit: &'a str, pub com: bool, pub ship_to: &'a str }
pub struct Thing<'a> { pub name: &'a str, pub kind: Option<&'a Id>, pub qty: u32, pub color: &'a str, pub image: Option<Id>, pub markup: i64, pub freight: i64, pub specs: &'a [(&'a str, &'a str)], pub parts: &'a [Part<'a>] }

/// What a task is attached to.
#[derive(Clone, Copy)]
pub enum About<'a> { Nothing, Item(&'a Id), Order(&'a Id) }

impl<'a> Seed<'a> {
    pub fn new(c: &'a Transaction<'a>, ctx: &'a Ctx, studio: &'a Id, people: &'a [Id; 3]) -> Res<Self> {
        crate::routes::auth::start_studio(c, "Rivera & Park", "America/Los_Angeles")?;
        let today = today(c)?.parse().map_err(|_| Fail::internal("demo", "today"))?;
        Ok(Self { c, ctx, studio, people, today, last: Cell::new(0) })
    }
    pub fn by(&self, who: usize) -> By<'_> {
        By::Person(&self.people[who], NAMES[who])
    }
    /// A day counted from today. Negative is the past.
    pub fn day(&self, days: i64) -> Day {
        self.today.saturating_add(days.days()).to_string()
    }
    /// The first hours of today would fall before midnight, so "today" is a moment ago.
    pub fn ago(days: i64) -> i64 {
        now().0 - if days == 0 { 60 } else { days * 86_400 }
    }
    /// Everything logged since the last call happened this many days ago.
    pub fn happened(&self, days: i64) -> Res<()> {
        self.c.execute("UPDATE activity SET at = ? WHERE n > ?", (Self::ago(days), self.last.get()))?;
        self.last.set(self.c.query_row("SELECT COALESCE(MAX(n), 0) FROM activity", [], |r| r.get(0))?);
        Ok(())
    }

    pub fn file(&self, name: &str, mime: &str, bytes: &[u8]) -> Res<Id> {
        let id = new_id();
        std::fs::write(self.ctx.file_path(self.studio, &id), bytes).map_err(|e| Fail::internal("file write", e.kind()))?;
        self.c.execute("INSERT INTO files (id, name, mime, size, created) VALUES (?, ?, ?, ?, ?)", (&id, name, mime, i64::try_from(bytes.len()).unwrap_or(0), now().0))?;
        Ok(id)
    }

    pub fn item(&self, project: &Id, room: &Id, t: &Thing) -> Res<Id> {
        let id = new_id();
        let specs: serde_json::Map<_, _> = t.specs.iter().map(|(k, v)| ((*k).to_owned(), (*v).into())).collect();
        self.c.prepare_cached(
            "INSERT INTO items (id, project_id, room_id, type_id, name, qty, color, image, specs, markup, freight, position, created)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, COALESCE(MAX(position), -1) + 1, ?12 FROM items WHERE room_id = ?3",
        )?.execute((&id, project, room, t.kind, t.name, t.qty, t.color, &t.image, serde_json::Value::Object(specs).to_string(), t.markup, t.freight, Self::ago(50)))?;
        for (i, p) in t.parts.iter().enumerate() {
            self.c.prepare_cached("INSERT INTO components (id, item_id, vendor_id, name, qty, unit, unit_cost, com, ship_to, position) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?
                .execute((new_id(), &id, p.vendor, p.name, p.qty, p.unit, p.cost, p.com, p.ship_to, i))?;
        }
        Ok(id)
    }
    /// An item's components, in order.
    pub fn parts(&self, item: &Id) -> Res<Vec<Id>> {
        Ok(self.c.prepare_cached("SELECT id FROM components WHERE item_id = ? ORDER BY position")?.query_map([item], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    pub fn propose(&self, project: &Id, items: &[Id], note: &str, days: i64) -> Res<Id> {
        let id = proposals::create(self.c, project, ProposalIn { item_ids: items.to_vec(), note: Some(note.into()) })?;
        signing::send(self.c, &id, self.by(SAM))?;
        self.c.execute("UPDATE proposals SET sent = ? WHERE id = ?", (Self::ago(days), &id))?;
        self.happened(days)?;
        Ok(id)
    }
    /// The client says yes to every line and signs.
    pub fn sign(&self, project: &Id, proposal: &Id, name: &str, days: i64) -> Res<()> {
        for line in proposals::load(self.c, proposal)?.lines {
            signing::decide(self.c, project, &line.id, LineDecisionIn { decision: Decision::Approved, comment: None })?;
        }
        signing::sign(self.c, project, proposal, &SignIn { name: name.into(), seen: None })?;
        self.c.execute("UPDATE proposals SET opened = ?1, signed = ?1 WHERE id = ?2", (Self::ago(days), proposal))?;
        self.happened(days)
    }
    pub fn pay(&self, proposal: &Id, note: &str, days: i64) -> Res<()> {
        signing::pay(self.c, proposal, PaymentIn { amount: None, note: note.into(), on: Some(self.day(-days)) }, self.by(SAM))?;
        self.c.execute("UPDATE proposals SET paid = ? WHERE id = ?", (Self::ago(days), proposal))?;
        self.happened(days)
    }

    /// One order for these components, sent.
    pub fn order(&self, project: &Id, parts: &[Id], who: usize, days: i64) -> Res<Id> {
        let po = ordering::generate(self.c, project, parts)?.pop().ok_or_else(|| Fail::internal("demo", "no order"))?;
        ordering::send(self.c, &po, self.by(who))?;
        self.c.execute("UPDATE pos SET created = ?1, sent = ?1 WHERE id = ?2", (Self::ago(days), &po))?;
        self.happened(days)?;
        Ok(po)
    }
    pub fn vendor_of(&self, po: &Id) -> Res<String> {
        Ok(self.c.prepare_cached("SELECT v.name FROM pos p JOIN vendors v ON v.id = p.vendor_id WHERE p.id = ?")?.query_row([po], |r| r.get(0))?)
    }
    pub fn acknowledge(&self, po: &Id, reference: &str, eta: i64, days: i64) -> Res<()> {
        let vendor = self.vendor_of(po)?;
        ordering::ack(self.c, po, AckIn { vendor_ref: Some(reference.into()), eta: Some(self.day(eta)), file: None }, By::Outside(&vendor))?;
        self.c.execute("UPDATE pos SET acknowledged = ? WHERE id = ?", (Self::ago(days), po))?;
        self.happened(days)
    }
    pub fn ship(&self, po: &Id, carrier: &str, number: &str, eta: i64, days: i64) -> Res<()> {
        let vendor = self.vendor_of(po)?;
        let b = ShipmentIn { carrier: carrier.into(), number: number.into(), shipped: Some(self.day(-days)), eta: Some(self.day(eta)), note: None };
        ordering::ship(self.c, po, b, By::Outside(&vendor))?;
        self.happened(days)
    }
    pub fn move_to(&self, parts: &[Id], column: &Id, days: i64) -> Res<()> {
        parts.iter().try_for_each(|k| receiving::shift(self.c, k, column, self.by(JO)))?;
        self.happened(days)
    }
    pub fn receive(&self, parts: &[Id], damaged: bool, note: &str, days: i64) -> Res<()> {
        receiving::receive(self.c, &ReceiveIn { component_ids: parts.to_vec(), damaged, note: note.into(), photo: None }, self.by(LEE))?;
        self.c.execute("UPDATE components SET received = ? WHERE id IN rarray(?)", (Self::ago(days), crate::db::list(parts)))?;
        self.happened(days)
    }

    /// The first payment arrives. If the contract is signed, the project starts.
    pub fn first_payment(&self, project: &Id, days: i64) -> Res<()> {
        let paid = PaymentIn { amount: None, note: "Bank transfer".into(), on: Some(self.day(-days)) };
        onboarding::settle(self.c, project, FirstPaymentIn { amount: None, waived: None, paid: Some(paid) }, &self.people[SAM], NAMES[SAM])?;
        self.c.execute("UPDATE projects SET upfront_paid = ? WHERE id = ?", (Self::ago(days), project))?;
        self.happened(days)
    }
    pub fn time(&self, project: &Id, who: usize, task: &str, days: i64, time: i64, bill: bool) -> Res<()> {
        self.c.prepare_cached("INSERT INTO time_entries (id, project_id, person_id, task, day, time, billed, billable) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")?
            .execute((new_id(), project, &self.people[who], task, self.day(-days), time, billable(Secs(time), 15).0, bill))?;
        Ok(())
    }
    pub fn task(&self, project: Option<&Id>, name: &str, due: Option<i64>, priority: Priority, who: Option<usize>, about: About) -> Res<()> {
        let (item, po) = match about { About::Nothing => (None, None), About::Item(id) => (Some(id), None), About::Order(id) => (None, Some(id)) };
        self.c.execute(
            "INSERT INTO tasks (id, project_id, name, due, priority, assignee, item_id, po_id, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (new_id(), project, name, due.map(|d| self.day(d)), priority.as_str(), who.map(|w| &self.people[w]), item, po, Self::ago(7)),
        )?;
        Ok(())
    }
}

pub fn pay_invoice(s: &Seed, invoice: &Id, days: i64) -> Res<()> {
    crate::routes::invoices::pay(s.c, invoice, PaymentIn { amount: None, note: "Bank transfer".into(), on: Some(s.day(-days)) }, s.by(SAM))?;
    s.c.execute("UPDATE invoices SET paid = ? WHERE id = ?", (Seed::ago(days), invoice))?;
    s.happened(days)
}
