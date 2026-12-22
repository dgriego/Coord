//! Bringing a client on board: contract, then first payment, then the project starts.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::{now, today};
use crate::error::{Fail, Res};
use crate::links;
use crate::model::{By, log, word};
use crate::routes::payments::{payments_for, record};
use crate::routes::signed::{self, Snapshot, snapshot};
use crate::routes::{contracts, signing::client_name};
use axum::Json;
use axum::extract::{Path, State};
use coord_core::types::*;
use coord_paper::show::{long_day, money};
use rusqlite::{Connection, Row, Transaction};
use std::collections::BTreeMap;

pub fn routes(api: Api) -> Api {
    let api = api.get("/api/projects/{id}/onboarding", Who::Member, show)
        .put("/api/projects/{id}/contract", Who::Member, fill)
        .post("/api/projects/{id}/contract/send", Who::Member, send_it)
        .post("/api/projects/{id}/contract/signed-elsewhere", Who::Owner, signed_elsewhere)
        .post("/api/projects/{id}/first-payment", Who::Costs, first_payment);
    contracts::routes(api)
}

type Values = BTreeMap<String, String>;

/// The project's side of the paperwork, as stored.
struct Paperwork {
    status: ContractStatus, template: Option<Id>, typed: Values, frozen: Option<Snapshot>,
    sent: Option<At>, signed: Option<At>, signed_by: String, signed_file: Option<Id>,
    upfront: Cents, waived: bool, paid: Option<At>, pending: bool, upfront_name: String,
    client: String, address: String, project: String,
}

fn paperwork(r: &Row) -> rusqlite::Result<Paperwork> {
    let at = |col: &str| Ok::<_, rusqlite::Error>(r.get::<_, Option<i64>>(col)?.map(At));
    let (typed, frozen): (String, Option<String>) = (r.get("contract_values")?, r.get("contract_snapshot")?);
    Ok(Paperwork {
        status: word(r, "contract_status")?, template: r.get("contract_template")?, typed: serde_json::from_str(&typed).unwrap_or_default(), frozen: snapshot(frozen.as_deref()),
        sent: at("contract_sent")?, signed: at("contract_signed")?, signed_by: r.get("contract_signed_by")?, signed_file: r.get("contract_signed_file")?,
        upfront: Cents(r.get("upfront")?), waived: r.get("upfront_waived")?, paid: at("upfront_paid")?, pending: word::<ProjectStatus>(r, "status")? == ProjectStatus::Pending,
        upfront_name: r.get("upfront_name")?, client: r.get("client_name")?, address: r.get("address")?, project: r.get("name")?,
    })
}

fn read(c: &Connection, project: &Id) -> Res<Paperwork> {
    Ok(c.prepare_cached("SELECT p.*, s.upfront_name FROM projects p, studio s WHERE p.id = ?")?.query_row([project], paperwork)?)
}

impl Paperwork {
    /// What Coord can write in a box by itself.
    fn known(&self, fills: &str, today: &str) -> String {
        match fills {
            "client.name" => self.client.clone(),
            "client.address" => self.address.clone(),
            "project.name" => self.project.clone(),
            "upfront.name" => self.upfront_name.clone(),
            "upfront.amount" => money(if self.waived { Cents(0) } else { self.upfront }),
            "today" => long_day(today),
            _ => String::new(),
        }
    }
    /// Known values, with anything typed for this client on top.
    fn values(&self, t: &ContractTemplate, today: &str) -> Values {
        let texts = t.fields.iter().filter(|f| f.kind == FieldKind::Text);
        texts.map(|f| (f.id.clone(), self.typed.get(&f.id).cloned().unwrap_or_else(|| self.known(&f.fills, today)))).collect()
    }
    /// A contract that has gone out already names its amount.
    fn amount_is_fixed(&self) -> bool {
        self.frozen.as_ref().is_some_and(|s| s.fields.iter().any(|f| f.fills == "upfront.amount"))
    }
}

pub fn load(c: &Connection, project: &Id) -> Res<Onboarding> {
    let p = read(c, project)?;
    let (template_id, values) = match &p.frozen {
        Some(frozen) => (p.template.clone(), frozen.values.clone()),
        None => match contracts::pick(c, p.template.as_ref())? {
            Some(t) => (Some(t.id.clone()), p.values(&t, &today(c)?)),
            None => (None, Values::new()),
        },
    };
    let payments = payments_for(c, project)?;
    Ok(Onboarding {
        contract: p.status, template_id, values, sent: p.sent, opened: None, signed: p.signed, signed_by: p.signed_by, signed_file: p.signed_file,
        upfront: p.upfront, upfront_waived: p.waived, upfront_paid: p.paid, upfront_received: payments.iter().map(|p| p.amount).sum(), payments,
    })
}

/// The answer to every request here. It knows two things the studio's own file doesn't: whether the
/// client opened their link, and the signed copy, which is made when first asked for.
async fn answer(ctx: &Ctx, actor: &Actor, project: Id) -> Res<Json<Onboarding>> {
    let copy = signed::file(ctx, &actor.db, &actor.studio_id, &project).await;
    let link = links::find(ctx, &actor.studio_id, LinkAudience::Client, &project).await?;
    let mut out = actor.db.read(move |c| load(c, &project)).await?;
    // If the copy couldn't be made, the page still opens. The reason is in the log.
    out.signed_file = copy.unwrap_or_default();
    out.opened = link.and_then(|l| l.opened).filter(|_| out.sent.is_some());
    Ok(Json(out))
}

async fn show(State(ctx): State<Ctx>, actor: Actor, Path(project): Path<Id>) -> Res<Json<Onboarding>> {
    answer(&ctx, &actor, project).await
}

/// Changing a contract the client hasn't signed takes it back, so nobody signs the old words.
async fn fill(State(ctx): State<Ctx>, actor: Actor, Path(project): Path<Id>, Body(b): Body<ContractValues>) -> Res<Json<Onboarding>> {
    let id = project.clone();
    actor.db.write(move |c| {
        let p = read(c, &id)?;
        unsigned(&p)?;
        let t = contracts::one(c, &b.template_id)?;
        let mut typed = Values::new();
        for f in t.fields.iter().filter(|f| f.kind == FieldKind::Text) {
            let Some(text) = b.values.get(&f.id) else { continue };
            let text = check::text("values", text, 500)?;
            // Only what differs is kept, so a new client name or amount still finds its way in.
            if text != p.known(&f.fills, &today(c)?) {
                typed.insert(f.id.clone(), text);
            }
        }
        let typed = serde_json::to_string(&typed).map_err(|_| Fail::internal("contract", "values"))?;
        c.execute("UPDATE projects SET contract_status = 'draft', contract_template = ?, contract_values = ?, contract_snapshot = NULL, contract_sent = NULL WHERE id = ?", (&t.id, typed, &id))?;
        Ok(())
    }).await?;
    answer(&ctx, &actor, project).await
}

fn unsigned(p: &Paperwork) -> Res<()> {
    if p.status == ContractStatus::Signed { Err(Fail::conflict("This contract is already signed.")) } else { Ok(()) }
}

#[derive(serde::Serialize)]
struct Sent { onboarding: Onboarding, link: ShareLink }

async fn send_it(State(ctx): State<Ctx>, actor: Actor, Path(project): Path<Id>) -> Res<Json<Sent>> {
    let (id, who) = (project.clone(), (actor.id.clone(), actor.name.clone()));
    actor.db.write(move |c| send(c, &id, By::Person(&who.0, &who.1))).await?;
    let link = links::ensure(&ctx, &actor.studio_id, LinkAudience::Client, &project).await?;
    let Json(onboarding) = answer(&ctx, &actor, project).await?;
    Ok(Json(Sent { onboarding, link }))
}

/// Freezes the words and shows them to the client. Sending again changes nothing.
pub fn send(c: &Transaction, project: &Id, by: By) -> Res<()> {
    let p = read(c, project)?;
    unsigned(&p)?;
    if p.status == ContractStatus::Sent {
        return Ok(());
    }
    let t = contracts::pick(c, p.template.as_ref())?.ok_or_else(|| Fail::conflict("Add your contract in settings first. If the client already signed one, mark it as signed."))?;
    let values = p.values(&t, &today(c)?);
    complete(&p, &t, &values)?;
    let frozen = serde_json::to_string(&Snapshot { file: t.file, fields: t.fields, values }).map_err(|_| Fail::internal("contract", "snapshot"))?;
    c.execute("UPDATE projects SET contract_status = 'sent', contract_template = ?, contract_snapshot = ?, contract_sent = ? WHERE id = ?", (&t.id, frozen, now().0, project))?;
    log(c, Some(project), by, &format!("sent the contract to {}", p.client), None, false)
}

fn complete(p: &Paperwork, t: &ContractTemplate, values: &Values) -> Res<()> {
    let texts = || t.fields.iter().filter(|f| f.kind == FieldKind::Text);
    if p.upfront.0 == 0 && !p.waived && texts().any(|f| f.fills == "upfront.amount") {
        return Err(Fail::field("amount", format!("Type the {} amount first, or waive it.", p.upfront_name.to_lowercase())));
    }
    match texts().find(|f| values.get(&f.id).is_none_or(|v| v.trim().is_empty())) {
        Some(f) if f.label.is_empty() => Err(Fail::field("values", format!("A box on page {} is still empty.", f.page))),
        Some(f) => Err(Fail::field("values", format!("“{}” is still empty.", f.label))),
        None => Ok(()),
    }
}

/// Signed on paper or somewhere else. There is no copy to stamp, because nobody signed one here.
async fn signed_elsewhere(State(ctx): State<Ctx>, actor: Actor, Path(project): Path<Id>) -> Res<Json<Onboarding>> {
    let (id, who) = (project.clone(), (actor.id.clone(), actor.name.clone()));
    actor.db.write(move |c| {
        unsigned(&read(c, &id)?)?;
        c.execute("UPDATE projects SET contract_status = 'signed', contract_signed = ?, contract_signed_by = '', contract_snapshot = NULL WHERE id = ?", (now().0, &id))?;
        log(c, Some(&id), By::Person(&who.0, &who.1), "marked the contract as signed", None, false)?;
        after_signing(c, &id)
    }).await?;
    answer(&ctx, &actor, project).await
}

async fn first_payment(State(ctx): State<Ctx>, actor: Actor, Path(project): Path<Id>, Body(b): Body<FirstPaymentIn>) -> Res<Json<Onboarding>> {
    let (id, who) = (project.clone(), (actor.id.clone(), actor.name.clone()));
    actor.db.write(move |c| settle(c, &id, b, &who.0, &who.1)).await?;
    answer(&ctx, &actor, project).await
}

/// Sets the amount, waives it, or records money, in that order when a request does more than one.
pub fn settle(c: &Transaction, project: &Id, b: FirstPaymentIn, person: &str, called: &str) -> Res<()> {
    let p = read(c, project)?;
    let by = || By::Person(person, called);
    let name = p.upfront_name.to_lowercase();
    let mut due = p.upfront;
    if let Some(amount) = b.amount.filter(|a| *a != p.upfront) {
        due = Cents(check::cents("amount", amount)?);
        still_open(&p)?;
        if p.amount_is_fixed() {
            return Err(Fail::conflict("The contract the client has names a different amount. Change the contract to take it back, then send it again."));
        }
        c.execute("UPDATE projects SET upfront = ? WHERE id = ?", (due.0, project))?;
    }
    if let Some(waived) = b.waived.filter(|w| *w != p.waived) {
        still_open(&p)?;
        c.execute("UPDATE projects SET upfront_waived = ? WHERE id = ?", (waived, project))?;
        if waived {
            log(c, Some(project), by(), &format!("waived the {name}"), None, false)?;
        }
    }
    if let Some(paid) = b.paid {
        if due.0 == 0 && p.pending && !p.waived {
            return Err(Fail::field("amount", format!("Type the {name} amount first.")));
        }
        record(c, project, "upfront", project, due, paid)?;
        log(c, Some(project), by(), &format!("recorded a {name} payment"), None, false)?;
    }
    after_signing(c, project)
}

fn still_open(p: &Paperwork) -> Res<()> {
    if p.pending && p.paid.is_none() { Ok(()) } else { Err(Fail::conflict("This is settled. The project has already started, or the money is in.")) }
}

/// Call this after a contract is signed or a first payment lands. Marks the payment as paid once all
/// of it is in, and starts the project when nothing is missing.
pub fn after_signing(c: &Transaction, project: &Id) -> Res<()> {
    c.execute(
        "UPDATE projects SET upfront_paid = ?1 WHERE id = ?2 AND upfront_paid IS NULL AND NOT upfront_waived AND upfront > 0
         AND upfront <= (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE target_id = ?2 AND kind = 'upfront')",
        (now().0, project),
    )?;
    let started = c.execute(
        "UPDATE projects SET status = 'active', rate = COALESCE(rate, (SELECT rate FROM studio)) WHERE id = ? AND status = 'pending' AND contract_status = 'signed'
         AND (upfront_waived OR upfront_paid IS NOT NULL OR (SELECT billing FROM studio) = 'plain')",
        [project],
    )?;
    if started == 1 {
        let name: String = c.query_row("SELECT name FROM projects WHERE id = ?", [project], |r| r.get(0))?;
        log(c, Some(project), By::Outside(&client_name(c, project)?), &format!("is on board. {name} can start"), None, true)?;
    }
    Ok(())
}
