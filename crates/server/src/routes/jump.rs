//! The jump box: type a few letters, go there.
use crate::access::{Actor, Api, Who};
use crate::error::Res;
use axum::Json;
use axum::extract::Query;
use coord_core::types::*;
use rusqlite::{Row, named_params};

pub fn routes(api: Api) -> Api {
    api.get("/api/jump", Who::Member, jump)
}

#[derive(serde::Deserialize)]
struct Asked { #[serde(default)] q: String }

/// Nothing typed yet: the projects that moved last.
const RECENT: &str = "SELECT 'project:' || p.id AS target, p.name AS label, p.client_name AS detail, p.color FROM projects p WHERE p.status <> 'archived'
    ORDER BY COALESCE((SELECT MAX(n) FROM activity a WHERE a.project_id = p.id), 0) DESC LIMIT 20";

/// Names that start with it, then names that hold it. Within each: projects, schedules, orders, items, vendors.
const FOUND: &str = "SELECT target, label, detail, color FROM (
      SELECT 'project:' || id AS target, name AS label, client_name || iif(status = 'archived', ', archived', '') AS detail, color, 0 AS kind,
        name LIKE :start ESCAPE '\\' OR code LIKE :start ESCAPE '\\' OR client_name LIKE :start ESCAPE '\\' AS first
      FROM projects WHERE name LIKE :any ESCAPE '\\' OR code LIKE :any ESCAPE '\\' OR client_name LIKE :any ESCAPE '\\'
      UNION ALL
      SELECT 'schedule:' || id, label, project, color, 1, label LIKE :start ESCAPE '\\'
      FROM (SELECT s.id, s.name || iif(s.name LIKE '%schedule%', '', ' schedule') AS label, p.name AS project, p.color FROM schedules s JOIN projects p ON p.id = s.project_id)
      WHERE label LIKE :any ESCAPE '\\'
      UNION ALL
      SELECT 'po:' || o.id, o.code, v.name || ', ' || p.name, p.color, 2, o.code LIKE :start ESCAPE '\\'
      FROM pos o JOIN vendors v ON v.id = o.vendor_id JOIN projects p ON p.id = o.project_id WHERE o.status <> 'draft' AND o.code LIKE :any ESCAPE '\\'
      UNION ALL
      SELECT 'item:' || i.id, i.name, r.name || ', ' || p.name, i.color, 3, i.name LIKE :start ESCAPE '\\'
      FROM items i JOIN rooms r ON r.id = i.room_id JOIN projects p ON p.id = i.project_id WHERE i.name LIKE :any ESCAPE '\\'
      UNION ALL
      SELECT 'vendor:' || id, name, 'Vendor', NULL, 4, name LIKE :start ESCAPE '\\' FROM vendors WHERE name LIKE :any ESCAPE '\\'
    ) ORDER BY first DESC, kind, label COLLATE NOCASE LIMIT 20";

async fn jump(actor: Actor, Query(a): Query<Asked>) -> Res<Json<Vec<JumpHit>>> {
    let typed: String = a.q.trim().chars().take(100).collect();
    let plain = typed.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
    let out = actor.db.read(move |c| {
        let row = |r: &Row| Ok(JumpHit { target: r.get(0)?, label: r.get(1)?, detail: r.get(2)?, color: r.get(3)? });
        let hits = if plain.is_empty() {
            c.prepare_cached(RECENT)?.query_map([], row)?.collect::<Result<_, _>>()?
        } else {
            c.prepare_cached(FOUND)?.query_map(named_params! { ":start": format!("{plain}%"), ":any": format!("%{plain}%") }, row)?.collect::<Result<_, _>>()?
        };
        Ok(hits)
    }).await?;
    Ok(Json(out))
}
