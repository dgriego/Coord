//! The parts of a flat fee.
use crate::access::{Actor, Api, Body, Who};
use crate::check;
use crate::db::{new_id, now};
use crate::error::{Fail, Res};
use axum::Json;
use axum::extract::Path;
use coord_core::types::*;
use rusqlite::{Connection, Transaction};

pub fn routes(api: Api) -> Api {
    api.get("/api/projects/{id}/milestones", Who::Costs, index)
        .post("/api/projects/{id}/milestones", Who::Costs, add)
        .patch("/api/milestones/{id}", Who::Costs, edit)
        .delete("/api/milestones/{id}", Who::Costs, remove)
}

type All = Res<Json<Vec<Milestone>>>;

fn all(c: &Connection, project: &Id) -> Res<Vec<Milestone>> {
    c.prepare_cached("SELECT 1 FROM projects WHERE id = ?")?.query_row([project], |_| Ok(()))?;
    let mut q = c.prepare_cached("SELECT * FROM milestones WHERE project_id = ? ORDER BY position")?;
    let rows = q.query_map([project], |r| {
        Ok(Milestone { id: r.get("id")?, name: r.get("name")?, amount: Cents(r.get("amount")?), done: r.get::<_, Option<i64>>("done")?.map(At), invoice_id: r.get("invoice_id")? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn amount(v: Cents) -> Res<i64> {
    if check::cents("amount", v)? == 0 { Err(Fail::field("amount", "Type how much this part costs.")) } else { Ok(v.0) }
}

/// The project of a part that isn't on an invoice yet.
fn open(c: &Transaction, id: &Id) -> Res<Id> {
    let (project, invoice): (Id, Option<Id>) = c.query_row("SELECT project_id, invoice_id FROM milestones WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    match invoice {
        Some(_) => Err(Fail::conflict("This part is on an invoice. Delete the draft invoice first to change it.")),
        None => Ok(project),
    }
}

async fn index(actor: Actor, Path(project): Path<Id>) -> All {
    Ok(Json(actor.db.read(move |c| all(c, &project)).await?))
}

async fn add(actor: Actor, Path(project): Path<Id>, Body(b): Body<MilestoneIn>) -> All {
    let (name, amount) = (check::name("name", &b.name)?, amount(b.amount)?);
    let out = actor.db.write(move |c| {
        c.execute(
            "INSERT INTO milestones (id, project_id, name, amount, position) SELECT ?1, ?2, ?3, ?4, COALESCE(MAX(position), 0) + 1 FROM milestones WHERE project_id = ?2",
            (new_id(), &project, name, amount),
        )?;
        all(c, &project)
    }).await?;
    Ok(Json(out))
}

async fn edit(actor: Actor, Path(id): Path<Id>, Body(b): Body<MilestonePatch>) -> All {
    let name = b.name.map(|n| check::name("name", &n)).transpose()?;
    let amount = b.amount.map(amount).transpose()?;
    let out = actor.db.write(move |c| {
        let project = open(c, &id)?;
        c.execute(
            "UPDATE milestones SET name = COALESCE(?2, name), amount = COALESCE(?3, amount), done = CASE ?4 WHEN 1 THEN COALESCE(done, ?5) WHEN 0 THEN NULL ELSE done END WHERE id = ?1",
            (&id, name, amount, b.done, now().0),
        )?;
        all(c, &project)
    }).await?;
    Ok(Json(out))
}

async fn remove(actor: Actor, Path(id): Path<Id>) -> All {
    let out = actor.db.write(move |c| {
        let project = open(c, &id)?;
        c.execute("DELETE FROM milestones WHERE id = ?", [&id])?;
        all(c, &project)
    }).await?;
    Ok(Json(out))
}
