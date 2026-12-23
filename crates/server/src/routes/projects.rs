//! Projects: the list, the hub and its details. Rooms are in `rooms.rs`, install day in `install.rs`.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::{Db, list as ids, new_id, now};
use crate::error::{Fail, Res};
use crate::links;
use crate::model::{self, ActivityOf, By, Pick, View, activity, log, word};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, named_params};

const COLORS: &[&str] = &["#b4532a", "#2f7d4f", "#3559c7", "#a8743a", "#7a5ba8", "#0e8a9a", "#a4476b", "#7b8b69"];

pub fn routes(api: Api) -> Api {
    let api = api.get("/api/projects", Who::Member, list)
        .post("/api/projects", Who::Member, create)
        .get("/api/projects/{id}", Who::Member, hub)
        .patch("/api/projects/{id}", Who::Member, edit)
        .delete("/api/projects/{id}", Who::Owner, remove);
    super::install::routes(super::rooms::routes(api))
}

#[derive(serde::Deserialize)]
struct Which { archived: Option<String> }

/// The sidebar: one query, and one pass over what needs someone.
async fn list(actor: Actor, Query(q): Query<Which>) -> Res<Json<Vec<ProjectCard>>> {
    let archived = q.archived.is_some_and(|v| v == "1");
    let out = actor.db.read(move |c| {
        let needs = super::daybook::counts(c)?;
        let row = |r: &Row| {
            let id: Id = r.get("id")?;
            let needs = needs.get(&id).copied().unwrap_or(0);
            Ok(ProjectCard {
                id, name: r.get("name")?, code: r.get("code")?, color: r.get("color")?, house: word(r, "house")?, client_name: r.get("client_name")?,
                status: word(r, "status")?, pinned: r.get("pinned")?, needs,
            })
        };
        Ok(c.prepare_cached(
            "SELECT p.*, n.person_id IS NOT NULL AS pinned FROM projects p LEFT JOIN pins n ON n.project_id = p.id AND n.person_id = ?
             WHERE (p.status = 'archived') = ? ORDER BY pinned DESC, p.name COLLATE NOCASE",
        )?.query_map((&actor.id, archived), row)?.collect::<Result<_, _>>()?)
    }).await?;
    Ok(Json(out))
}

/// Everyone named is someone in this studio.
pub fn known_people(c: &Connection, field: &'static str, people: &[Id]) -> Res<()> {
    let found: usize = c.prepare_cached("SELECT COUNT(*) FROM people WHERE id IN rarray(?)")?.query_row([ids(people)], |r| r.get(0))?;
    let asked = people.iter().collect::<std::collections::HashSet<_>>().len();
    if found == asked { Ok(()) } else { Err(Fail::field(field, "Pick someone in the studio.")) }
}

fn code_taken(c: &Connection, code: &str, except: &str) -> Res<bool> {
    Ok(c.prepare_cached("SELECT 1 FROM projects WHERE code = ? AND id <> ?")?.query_row((code, except), |_| Ok(())).optional()?.is_some())
}

/// Letters and numbers only, because it starts every PO number: HILL gives HILL-01.
fn typed_code(s: &str) -> Res<String> {
    let code = s.trim().to_uppercase();
    let ok = (2..=8).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric());
    if ok { Ok(code) } else { Err(Fail::field("code", "Use 2 to 8 letters or numbers.")) }
}

/// "The Hillside House" gives HILL, or HILL2 when that's taken.
fn code_from(c: &Connection, name: &str) -> Res<String> {
    let words = name.to_uppercase();
    let words = words.strip_prefix("THE ").unwrap_or(&words);
    let mut stem: String = words.chars().filter(char::is_ascii_alphanumeric).take(4).collect();
    if stem.is_empty() {
        stem = "JOB".into();
    }
    let taken: std::collections::HashSet<String> = c.prepare_cached("SELECT code FROM projects WHERE code >= ?1 AND code < ?1 || '~'")?.query_map([&stem], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let free = std::iter::once(stem.clone()).chain((2..).map(|n| format!("{stem}{n}"))).find(|code| !taken.contains(code));
    Ok(free.expect("the numbers don't run out"))
}

async fn create(actor: Actor, Body(b): Body<ProjectIn>) -> Res<Json<Created>> {
    let (name, client) = (check::name("name", &b.name)?, check::name("client_name", &b.client_name)?);
    let (email, address) = (check::text("client_email", &b.client_email, 254)?, check::text("address", &b.address, 1000)?);
    let code = b.code.as_deref().filter(|s| !s.trim().is_empty()).map(typed_code).transpose()?;
    let color = b.color.map(|s| check::color("color", &s)).transpose()?;
    let lead = b.lead.as_deref().and_then(check::id);
    let rooms = b.rooms.iter().map(|r| check::name("rooms", r)).collect::<Res<Vec<_>>>()?;
    let id = actor.db.write(move |c| {
        known_people(c, "lead", lead.as_slice())?;
        known_people(c, "team", &b.team)?;
        let code = match code {
            Some(code) if code_taken(c, &code, "")? => return Err(Fail::field("code", "Another project uses that code.")),
            Some(code) => code,
            None => code_from(c, &name)?,
        };
        let n: usize = c.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
        let id = new_id();
        // A studio that doesn't take a first payment has nothing to wait for.
        c.execute(
            "INSERT INTO projects (id, name, code, color, house, client_name, client_email, address, lead, created, tax, upfront, upfront_waived)
             SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, tax, iif(billing = 'plain', 0, upfront_default), billing = 'plain' FROM studio",
            (&id, &name, code, color.unwrap_or_else(|| COLORS[n % COLORS.len()].into()), b.house.unwrap_or(HouseStyle::Cottage).as_str(), client, email, address, lead, now().0),
        )?;
        c.execute("INSERT INTO pins (person_id, project_id) VALUES (?, ?)", (&actor.id, &id))?;
        set_team(c, &id, &b.team)?;
        let mut add = c.prepare_cached("INSERT INTO rooms (id, project_id, name, position) VALUES (?, ?, ?, ?)")?;
        for (i, room) in rooms.iter().enumerate() {
            add.execute((new_id(), &id, room, i))?;
        }
        log(c, Some(&id), By::Person(&actor.id, &actor.name), &format!("started {name}"), None, false)?;
        Ok(id)
    }).await?;
    Ok(Json(Created { id }))
}

fn set_team(c: &Transaction, project: &Id, team: &[Id]) -> Res<()> {
    c.prepare_cached("DELETE FROM project_team WHERE project_id = ?")?.execute([project])?;
    c.prepare_cached("INSERT INTO project_team (project_id, person_id) SELECT ?, id FROM people WHERE id IN rarray(?)")?.execute((project, ids(team)))?;
    Ok(())
}

/// A project as this person sees it: pins are their own.
pub fn one(c: &Connection, id: &Id, person: &Id) -> Res<Project> {
    let team = c.prepare_cached("SELECT person_id FROM project_team WHERE project_id = ?")?.query_map([id], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let row = |r: &Row| {
        Ok(Project {
            id: r.get("id")?, name: r.get("name")?, code: r.get("code")?, color: r.get("color")?, house: word(r, "house")?, status: word(r, "status")?, pinned: r.get("pinned")?,
            client_name: r.get("client_name")?, client_email: r.get("client_email")?, client_phone: r.get("client_phone")?, address: r.get("address")?,
            lead: r.get("lead")?, team, rate: r.get::<_, Option<i64>>("rate")?.map(Cents), budget: r.get::<_, Option<i64>>("budget")?.map(Secs),
            tax: Ppm(r.get("tax")?), install_date: r.get("install_date")?, created: At(r.get("created")?),
        })
    };
    Ok(c.prepare_cached("SELECT p.*, EXISTS (SELECT 1 FROM pins WHERE person_id = ? AND project_id = p.id) AS pinned FROM projects p WHERE id = ?")?.query_row((person, id), row)?)
}

/// The whole project page. The number of queries doesn't grow with the project.
async fn hub(actor: Actor, Path(id): Path<Id>) -> Res<Json<Hub>> {
    let hub = actor.db.read(move |c| {
        let project = one(c, &id, &actor.id)?;
        let view = View::of(actor.sees_costs);
        let items = model::items(c, Pick::Project(&id), view)?;
        let counts = c.prepare_cached(
            "SELECT (SELECT COUNT(*) FROM proposals WHERE project_id = :p), (SELECT COUNT(*) FROM pos WHERE project_id = :p AND status <> 'cancelled'),
             (SELECT COUNT(*) FROM schedules WHERE project_id = :p), (SELECT COUNT(*) FROM invoices WHERE project_id = :p)",
        )?.query_row(named_params! { ":p": id }, |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let onboarding = match project.status {
            ProjectStatus::Pending => Some(super::onboarding::load(c, &id)?),
            ProjectStatus::Active | ProjectStatus::Archived => None,
        };
        Ok(Hub {
            rooms: super::rooms::with_money(c, &id, &items)?, cards: super::daybook::for_project(c, &id, view)?, tasks: super::tasks::open_for(c, &id)?,
            notes: super::rooms::notes(c, &id)?, activity: activity(c, ActivityOf::Project, &id, 30)?, time: super::time::summary(c, &id)?,
            project, items, onboarding, proposals: counts.0, orders: counts.1, schedules: counts.2, invoices: counts.3,
        })
    }).await?;
    Ok(Json(hub))
}

/// What a project edit may not do, given where the project is.
fn may_edit(c: &Connection, before: &Project, b: &ProjectPatch, code: Option<&String>) -> Res<()> {
    if before.status == ProjectStatus::Pending && (b.rate.is_some() || b.budget.is_some()) {
        return Err(Fail::conflict("The rate and hours are set once the contract is signed and the first payment is in."));
    }
    let Some(code) = code.filter(|code| **code != before.code) else { return Ok(()) };
    if po_was_sent(c, &before.id)? {
        return Err(Fail::conflict("The code is on a purchase order that was sent, so it can't change now."));
    }
    if code_taken(c, code, &before.id)? {
        return Err(Fail::field("code", "Another project uses that code."));
    }
    Ok(())
}

fn po_was_sent(c: &Connection, project: &Id) -> Res<bool> {
    Ok(c.prepare_cached("SELECT EXISTS (SELECT 1 FROM pos WHERE project_id = ? AND sent IS NOT NULL)")?.query_row([project], |r| r.get(0))?)
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<ProjectPatch>) -> Res<Json<Project>> {
    let code = b.code.as_deref().map(typed_code).transpose()?;
    let out = actor.db.write(move |c| {
        let before = one(c, &id, &actor.id)?;
        may_edit(c, &before, &b, code.as_ref())?;
        save_edit(c, &id, &b, code)?;
        if let Some(team) = &b.team {
            known_people(c, "team", team)?;
            set_team(c, &id, team)?;
        }
        match b.pinned {
            Some(true) => c.execute("INSERT OR IGNORE INTO pins (person_id, project_id) VALUES (?, ?)", (&actor.id, &id))?,
            Some(false) => c.execute("DELETE FROM pins WHERE person_id = ? AND project_id = ?", (&actor.id, &id))?,
            None => 0,
        };
        let after = one(c, &id, &actor.id)?;
        let archived = after.status == ProjectStatus::Archived;
        if archived != (before.status == ProjectStatus::Archived) {
            log(c, Some(&id), By::Person(&actor.id, &actor.name), if archived { "archived the project" } else { "brought the project back" }, None, false)?;
        }
        Ok(after)
    }).await?;
    Ok(Json(out))
}

/// Writes the plain fields. A project brought back from the archive picks up where it was.
fn save_edit(c: &Transaction, id: &Id, b: &ProjectPatch, code: Option<String>) -> Res<()> {
    let name = b.name.as_deref().map(|s| check::name("name", s)).transpose()?;
    let client = b.client_name.as_deref().map(|s| check::name("client_name", s)).transpose()?;
    let text = |field, s: &Option<String>, max| s.as_deref().map(|s| check::text(field, s, max)).transpose();
    let color = b.color.as_deref().map(|s| check::color("color", s)).transpose()?;
    let install = b.install_date.as_deref().map(|s| check::day("install_date", s)).transpose()?;
    let lead = b.lead.as_deref().map(check::id);
    known_people(c, "lead", lead.as_ref().and_then(Option::as_ref).map_or(&[], std::slice::from_ref))?;
    c.prepare_cached(
        "UPDATE projects SET name = COALESCE(:name, name), code = COALESCE(:code, code), color = COALESCE(:color, color), house = COALESCE(:house, house), client_name = COALESCE(:client, client_name),
         client_email = COALESCE(:email, client_email), client_phone = COALESCE(:phone, client_phone), address = COALESCE(:address, address),
         lead = CASE WHEN :lead_set THEN :lead ELSE lead END, install_date = CASE WHEN :install_set THEN :install ELSE install_date END,
         rate = COALESCE(:rate, rate), budget = COALESCE(:budget, budget), tax = COALESCE(:tax, tax),
         status = CASE WHEN :archived THEN 'archived' WHEN :archived IS NULL OR status <> 'archived' THEN status
           WHEN contract_status = 'signed' AND (upfront_waived OR upfront_paid IS NOT NULL) THEN 'active' ELSE 'pending' END
         WHERE id = :id",
    )?.execute(named_params! {
        ":name": name, ":code": code, ":color": color, ":house": b.house.map(HouseStyle::as_str), ":client": client, ":email": text("client_email", &b.client_email, 254)?,
        ":phone": text("client_phone", &b.client_phone, 50)?, ":address": text("address", &b.address, 1000)?,
        ":lead_set": lead.is_some(), ":lead": lead.flatten(), ":install_set": install.is_some(), ":install": install.flatten(),
        ":rate": b.rate.map(|v| check::cents("rate", v)).transpose()?, ":budget": b.budget.map(|v| check::secs("budget", v)).transpose()?,
        ":tax": b.tax.map(|v| check::ppm("tax", v)).transpose()?, ":archived": b.archived, ":id": id,
    })?;
    Ok(())
}

async fn remove(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    delete(actor.db, id.clone()).await?;
    links::turn_off(&ctx, &actor.studio_id, LinkAudience::Client, &id).await?;
    links::turn_off(&ctx, &actor.studio_id, LinkAudience::Trade, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(db: Db, id: Id) -> Res<()> {
    db.write(move |c| {
        if po_was_sent(c, &id)? {
            return Err(Fail::conflict("A purchase order was sent for this project, so its history has to stay. Archive it instead."));
        }
        let money: bool = c.query_row("SELECT EXISTS (SELECT 1 FROM payments WHERE project_id = ?1) OR EXISTS (SELECT 1 FROM invoices WHERE project_id = ?1 AND sent IS NOT NULL)", [&id], |r| r.get(0))?;
        if money {
            return Err(Fail::conflict("Money was recorded for this project, so its history has to stay. Archive it instead."));
        }
        c.execute("DELETE FROM projects WHERE id = ?", [&id])?;
        Ok(())
    }).await
}
