//! Every line being ordered, across projects, in the studio's own columns.
use crate::access::{Actor, Api, Body, Who};
use crate::error::{Fail, Res};
use crate::model::{By, Pick, View, items, one_item, word};
use crate::routes::columns;
use crate::routes::flags::{Clock, ETA, flag};
use crate::routes::receiving::{add_cutting, judge, receive, shift};
use axum::Json;
use axum::extract::{Path, Query};
use coord_core::types::*;
use rusqlite::{Connection, Row, ToSql};
use std::collections::HashMap;

const PER_COLUMN: u32 = 30;
const PER_PAGE: u32 = 50;

pub fn routes(api: Api) -> Api {
    api.get("/api/board", Who::Member, show)
        .post("/api/columns", Who::Member, columns::add)
        .patch("/api/columns/{id}", Who::Member, columns::edit)
        .delete("/api/columns/{id}", Who::Member, columns::delete)
        .post("/api/components/{id}/move", Who::Member, move_it)
        .post("/api/components/{id}/cutting", Who::Member, cutting)
        .post("/api/components/{id}/cfa", Who::Member, cfa)
        .post("/api/receive", Who::Member, receive_it)
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct Ask { q: String, project: Id, vendor: Id, flagged: String, view: String, column: Id, page: u32 }

async fn show(actor: Actor, Query(ask): Query<Ask>) -> Res<Json<Board>> {
    Ok(Json(actor.db.read(move |c| board(c, &ask)).await?))
}

async fn move_it(actor: Actor, Path(id): Path<Id>, Body(b): Body<MoveIn>) -> Res<Json<OrderLine>> {
    let who = (actor.id, actor.name);
    let out = actor.db.write(move |c| {
        shift(c, &id, &b.column_id, By::Person(&who.0, &who.1))?;
        let clock = Clock::read(c)?;
        let mut params = clock.params();
        params.push((":id", &id));
        lines(c, "k.id = :id", "1", &params)?.pop().ok_or_else(Fail::not_found)
    }).await?;
    Ok(Json(out))
}

#[derive(serde::Deserialize)]
struct CuttingIn { file_id: Id, #[serde(default)] lot: String }

async fn cutting(actor: Actor, Path(id): Path<Id>, Body(b): Body<CuttingIn>) -> Res<Json<Item>> {
    let (who, view) = ((actor.id, actor.name), View::of(actor.sees_costs));
    let out = actor.db.write(move |c| {
        let item = add_cutting(c, &id, &b.file_id, &b.lot, By::Person(&who.0, &who.1))?;
        one_item(c, &item, view)
    }).await?;
    Ok(Json(out))
}

async fn cfa(actor: Actor, Path(id): Path<Id>, Body(b): Body<CfaIn>) -> Res<Json<Item>> {
    let (who, view) = ((actor.id, actor.name), View::of(actor.sees_costs));
    let out = actor.db.write(move |c| {
        let item = judge(c, &id, &b, By::Person(&who.0, &who.1))?;
        one_item(c, &item, view)
    }).await?;
    Ok(Json(out))
}

async fn receive_it(actor: Actor, Body(b): Body<ReceiveIn>) -> Res<Json<Vec<Item>>> {
    let (who, view) = ((actor.id, actor.name), View::of(actor.sees_costs));
    let out = actor.db.write(move |c| {
        let ids = receive(c, &b, By::Person(&who.0, &who.1))?;
        items(c, Pick::Ids(&ids), view)
    }).await?;
    Ok(Json(out))
}

/// `page` starts at 1. The same number of queries however many lines there are, plus one per column.
pub fn board(c: &Connection, ask: &Ask) -> Res<Board> {
    let clock = Clock::read(c)?;
    let found = Filter::new(ask);
    let mut params = clock.params();
    params.extend(found.params());
    let mut columns = columns::all(c)?;
    let (counts, flagged) = count(c, &found, &params)?;
    for column in &mut columns {
        column.count = counts.get(&column.id).copied().unwrap_or(0);
    }
    let only = if found.flagged { format!("{} AND {} IS NOT NULL", found.sql, flag()) } else { found.sql.clone() };
    let (list, per) = (ask.view == "list", if ask.view == "list" { PER_PAGE } else { PER_COLUMN });
    let skip = i64::from(ask.page.max(1) - 1) * i64::from(per);
    params.extend([(":per", &per as &dyn ToSql), (":skip", &skip)]);
    let mut out = vec![];
    if list {
        out = lines(c, &only, "b.position, k.rowid DESC LIMIT :per OFFSET :skip", &params)?;
    } else {
        for column in columns.iter().filter(|b| b.count > 0 && (ask.column.is_empty() || ask.column == b.id)) {
            let mut params = params.clone();
            params.push((":column", &column.id));
            out.extend(lines(c, &format!("k.column_id = :column AND {only}"), "k.rowid DESC LIMIT :per OFFSET :skip", &params)?);
        }
    }
    Ok(Board { total: columns.iter().map(|b| b.count).sum(), columns, lines: out, flagged })
}

/// Only the conditions that are in use, so the database can pick the right index.
struct Filter<'a> { sql: String, ask: &'a Ask, like: String, flagged: bool }

impl<'a> Filter<'a> {
    fn new(ask: &'a Ask) -> Self {
        let mut sql = "j.status <> 'archived'".to_owned();
        if !ask.project.is_empty() {
            sql.push_str(" AND i.project_id = :project");
        }
        if !ask.vendor.is_empty() {
            sql.push_str(" AND k.vendor_id = :vendor");
        }
        if !ask.q.trim().is_empty() {
            let any = ["k.name", "i.name", "v.name", "p.code", "j.name", "j.code"].map(|f| format!("{f} LIKE :q ESCAPE '\\'")).join(" OR ");
            sql.push_str(&format!(" AND ({any})"));
        }
        let q = ask.q.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        Self { sql, ask, like: format!("%{q}%"), flagged: !matches!(ask.flagged.as_str(), "" | "0" | "false") }
    }
    fn params(&self) -> Vec<(&'static str, &dyn ToSql)> {
        let mut out: Vec<(&'static str, &dyn ToSql)> = vec![];
        if !self.ask.project.is_empty() {
            out.push((":project", &self.ask.project));
        }
        if !self.ask.vendor.is_empty() {
            out.push((":vendor", &self.ask.vendor));
        }
        if !self.ask.q.trim().is_empty() {
            out.push((":q", &self.like));
        }
        out
    }
}

const FROM: &str = "FROM components k JOIN board_columns b ON b.id = k.column_id JOIN items i ON i.id = k.item_id JOIN projects j ON j.id = i.project_id
  LEFT JOIN vendors v ON v.id = k.vendor_id LEFT JOIN pos p ON p.id = k.po_id";

/// Lines per column with every filter on, and how many are flagged whether or not that filter is.
fn count(c: &Connection, found: &Filter, params: &[(&str, &dyn ToSql)]) -> Res<(HashMap<Id, u32>, u32)> {
    let mut q = c.prepare_cached(&format!("SELECT k.column_id, COUNT(*), COUNT({}) {FROM} WHERE {} GROUP BY k.column_id", flag(), found.sql))?;
    let rows = q.query_map(params, |r| Ok((r.get::<_, Id>(0)?, r.get::<_, u32>(1)?, r.get::<_, u32>(2)?)))?.collect::<Result<Vec<_>, _>>()?;
    let flagged = rows.iter().map(|r| r.2).sum();
    Ok((rows.into_iter().map(|(id, all, flags)| (id, if found.flagged { flags } else { all })).collect(), flagged))
}

pub fn lines_sql(only: &str, order: &str) -> String {
    format!(
        "SELECT k.id, k.item_id, k.name, i.name AS item_name, i.color, i.project_id, j.code AS project_code, j.color AS project_color, k.vendor_id, v.name AS vendor_name,
           k.po_id, CASE p.status WHEN 'draft' THEN 'Draft' ELSE p.code END AS po_code, k.column_id, b.stage, k.com, {ETA} AS eta, {} AS flag
         {FROM} WHERE {only} ORDER BY {order}",
        flag()
    )
}

fn lines(c: &Connection, only: &str, order: &str, params: &[(&str, &dyn ToSql)]) -> Res<Vec<OrderLine>> {
    Ok(c.prepare_cached(&lines_sql(only, order))?.query_map(params, line)?.collect::<Result<_, _>>()?)
}

fn line(r: &Row) -> rusqlite::Result<OrderLine> {
    Ok(OrderLine {
        id: r.get("id")?, item_id: r.get("item_id")?, name: r.get("name")?, item_name: r.get("item_name")?, color: r.get("color")?,
        project_id: r.get("project_id")?, project_code: r.get("project_code")?, project_color: r.get("project_color")?,
        vendor_id: r.get("vendor_id")?, vendor_name: r.get("vendor_name")?, po_id: r.get("po_id")?, po_code: r.get("po_code")?,
        column_id: r.get("column_id")?, stage: word(r, "stage")?, com: r.get("com")?, eta: r.get("eta")?, flag: r.get("flag")?,
    })
}
