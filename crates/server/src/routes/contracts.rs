//! The studio's own contracts: a PDF each, with boxes where the words and the signature go.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::new_id;
use crate::error::{Fail, Res};
use crate::routes::files;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row};
use std::collections::HashSet;

/// What Coord knows and can write by itself.
const FILLS: [&str; 6] = ["client.name", "client.address", "project.name", "upfront.name", "upfront.amount", "today"];

pub fn routes(api: Api) -> Api {
    api.get("/api/contracts", Who::Member, index).post("/api/contracts", Who::Owner, add).patch("/api/contracts/{id}", Who::Owner, edit).delete("/api/contracts/{id}", Who::Owner, remove)
}

fn template(r: &Row) -> rusqlite::Result<ContractTemplate> {
    let fields: String = r.get("fields")?;
    Ok(ContractTemplate { id: r.get("id")?, name: r.get("name")?, file: r.get("file")?, fields: serde_json::from_str(&fields).unwrap_or_default() })
}

/// A template that is still in use, or the first one when there's nothing to go by.
pub fn pick(c: &Connection, id: Option<&Id>) -> Res<Option<ContractTemplate>> {
    let mut q = c.prepare_cached("SELECT * FROM contract_templates WHERE NOT archived ORDER BY id IS ?1 DESC, rowid LIMIT 1")?;
    Ok(q.query_row([id], template).optional()?)
}

pub fn one(c: &Connection, id: &Id) -> Res<ContractTemplate> {
    Ok(c.prepare_cached("SELECT * FROM contract_templates WHERE id = ? AND NOT archived")?.query_row([id], template)?)
}

async fn index(actor: Actor) -> Res<Json<Vec<ContractTemplate>>> {
    let all = actor.db.read(|c| Ok(c.prepare_cached("SELECT * FROM contract_templates WHERE NOT archived ORDER BY rowid")?.query_map([], template)?.collect::<Result<_, _>>()?)).await?;
    Ok(Json(all))
}

async fn add(State(ctx): State<Ctx>, actor: Actor, Body(b): Body<TemplateIn>) -> Res<Json<ContractTemplate>> {
    let name = check::name("name", &b.name)?;
    let file = b.file.clone();
    let kind = actor.db.read(move |c| Ok(files::info(c, &file)?.map(|f| f.mime))).await?;
    if kind.as_deref() != Some("application/pdf") {
        return Err(Fail::field("file", "Choose your contract as a PDF."));
    }
    pages(&ctx, &actor.studio_id, &b.file).await?;
    let t = ContractTemplate { id: new_id(), name, file: b.file, fields: vec![] };
    let row = t.clone();
    actor.db.write(move |c| Ok(c.execute("INSERT INTO contract_templates (id, name, file) VALUES (?, ?, ?)", (row.id, row.name, row.file))?)).await?;
    Ok(Json(t))
}

/// Opening it now means the signed copy can be made later.
async fn pages(ctx: &Ctx, studio: &Id, file: &Id) -> Res<u32> {
    let bytes = tokio::fs::read(ctx.file_path(studio, file)).await.map_err(|e| Fail::internal("file read", e.kind()))?;
    let count = tokio::task::spawn_blocking(move || coord_paper::page_count(&bytes)).await.map_err(|_| Fail::internal("contract", "panicked"))?;
    count.map_err(|_| Fail::field("file", "Coord can't open that PDF. If it has a password, save a copy without one and try again."))
}

async fn edit(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Body(b): Body<TemplatePatch>) -> Res<Json<ContractTemplate>> {
    let name = b.name.map(|n| check::name("name", &n)).transpose()?;
    let fields = match b.fields {
        Some(fields) => {
            let of = id.clone();
            let file = actor.db.read(move |c| Ok(one(c, &of)?.file)).await?;
            let pages = pages(&ctx, &actor.studio_id, &file).await?;
            Some(serde_json::to_string(&checked(fields, pages)?).map_err(|_| Fail::internal("contract", "fields"))?)
        }
        None => None,
    };
    let out = actor.db.write(move |c| {
        c.execute("UPDATE contract_templates SET name = COALESCE(?, name), fields = COALESCE(?, fields) WHERE id = ? AND NOT archived", (name, fields, &id))?;
        one(c, &id)
    }).await?;
    Ok(Json(out))
}

fn checked(fields: Vec<ContractField>, pages: u32) -> Res<Vec<ContractField>> {
    let mut ids = HashSet::new();
    if fields.len() > 200 {
        return Err(Fail::field("fields", "That's more boxes than a contract can hold."));
    }
    fields.into_iter().map(|f| {
        let inside = |n: f64| (0.0..=1.0).contains(&n);
        let fits = inside(f.x) && inside(f.y) && f.w > 0.0 && f.h > 0.0 && f.x + f.w <= 1.001 && f.y + f.h <= 1.001 && (1..=pages).contains(&f.page);
        if !fits {
            return Err(Fail::field("fields", "One of the boxes is off the page."));
        }
        if f.id.is_empty() || f.id.len() > 64 || !ids.insert(f.id.clone()) || !(f.fills.is_empty() || FILLS.contains(&f.fills.as_str())) {
            return Err(Fail::field("fields", "Coord couldn't read one of the boxes."));
        }
        Ok(ContractField { label: check::text("fields", &f.label, 100)?, ..f })
    }).collect()
}

/// Contracts already sent keep their own copy, so this only stops it being used again.
async fn remove(actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    let n = actor.db.write(move |c| Ok(c.execute("UPDATE contract_templates SET archived = 1 WHERE id = ? AND NOT archived", [id])?)).await?;
    if n == 0 { Err(Fail::not_found()) } else { Ok(StatusCode::NO_CONTENT) }
}
