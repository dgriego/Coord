//! Photos and documents. Checked by content, not by name, and kept inside the studio's folder.
//! A photo loses where and when it was taken before it's stored.
use crate::access::{Actor, Api, Guest, Who};
use crate::app::Ctx;
use crate::check;
use crate::db::{Db, new_id, now};
use crate::error::{Fail, Res};
use crate::photo;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::Response;
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension};

const MAX_FILE: usize = 25 * 1024 * 1024;

pub fn routes(api: Api) -> Api {
    let mut api = api.post("/api/files", Who::Member, upload).get("/api/files/{id}", Who::Member, read).get("/api/public/{link}/files/{id}", Who::AnyLink, read_public);
    api.router = api.router.layer(axum::extract::DefaultBodyLimit::max(MAX_FILE));
    api
}

#[derive(serde::Deserialize)]
pub struct Named { name: String, /** Shows what the studio pays. */ #[serde(default)] private: bool }

/// The body is the file itself.
async fn upload(State(ctx): State<Ctx>, actor: Actor, Query(q): Query<Named>, body: Bytes) -> Res<Json<FileInfo>> {
    Ok(Json(store(&ctx, &actor.db, &actor.studio_id, &q.name, body, q.private).await?))
}

pub async fn store(ctx: &Ctx, db: &Db, studio: &Id, name: &str, body: Bytes, private: bool) -> Res<FileInfo> {
    let mime = kind(&body).ok_or_else(|| Fail::field("file", "Coord takes photos (JPEG, PNG, WebP, GIF) and PDFs."))?;
    let body = photo::without_details(mime, body);
    let info = FileInfo { id: new_id(), name: check::text("name", name, 200)?, mime: mime.into(), size: i64::try_from(body.len()).unwrap_or(i64::MAX) };
    crate::work::write_file(ctx.file_path(studio, &info.id), body).await.map_err(|e| Fail::internal("file write", e.kind()))?;
    let row = info.clone();
    db.write(move |c| {
        c.execute("INSERT INTO files (id, name, mime, size, private, created) VALUES (?, ?, ?, ?, ?, ?)", (row.id, row.name, row.mime, row.size, private, now().0))?;
        Ok(())
    }).await?;
    Ok(info)
}

/// What the first bytes say it is.
fn kind(b: &[u8]) -> Option<&'static str> {
    match b {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        [b'%', b'P', b'D', b'F', b'-', ..] => Some("application/pdf"),
        _ => None,
    }
}

pub fn info(c: &Connection, id: &Id) -> Res<Option<FileInfo>> {
    let row = |r: &rusqlite::Row| Ok(FileInfo { id: r.get(0)?, name: r.get(1)?, mime: r.get(2)?, size: r.get(3)? });
    Ok(c.prepare_cached("SELECT id, name, mime, size FROM files WHERE id = ?")?.query_row([id], row).optional()?)
}

async fn read(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<Response> {
    let file = actor.db.read(move |c| {
        let private: bool = c.prepare_cached("SELECT private FROM files WHERE id = ?")?.query_row([&id], |r| r.get(0))?;
        if private && !actor.sees_costs {
            return Err(Fail::forbidden());
        }
        info(c, &id)?.ok_or_else(Fail::not_found)
    }).await?;
    send(&ctx, &actor.studio_id, file).await
}

/// A link opens only the files its own page shows.
async fn read_public(State(ctx): State<Ctx>, guest: Guest, Path((_, id)): Path<(Id, Id)>) -> Res<Response> {
    let (audience, target) = (guest.audience, guest.target_id.clone());
    let file = guest.db.read(move |c| {
        let shown = match audience {
            LinkAudience::Client => {
                "SELECT 1 FROM items WHERE project_id = :t AND image = :f UNION ALL
                 SELECT 1 FROM proposal_lines l JOIN proposals p ON p.id = l.proposal_id WHERE p.project_id = :t AND p.status <> 'draft' AND l.image = :f UNION ALL
                 SELECT 1 FROM projects WHERE id = :t AND (contract_signed_file = :f OR (contract_status <> 'none' AND contract_status <> 'draft' AND contract_snapshot ->> 'file' = :f))"
            }
            LinkAudience::Vendor => "SELECT 1 FROM components WHERE po_id = :t AND cutting_file = :f",
            LinkAudience::Trade => {
                "SELECT 1 FROM schedules s JOIN revisions v ON v.schedule_id = s.id, json_each(v.rows) j
                 WHERE s.project_id = :t AND j.value ->> 'image' = :f"
            }
        };
        c.prepare_cached(shown)?.query_row(rusqlite::named_params! { ":t": target, ":f": id }, |_| Ok(()))?;
        info(c, &id)?.ok_or_else(Fail::not_found)
    }).await?;
    send(&ctx, &guest.studio_id, file).await
}

async fn send(ctx: &Ctx, studio: &Id, file: FileInfo) -> Res<Response> {
    let bytes = crate::work::read_file(ctx.file_path(studio, &file.id)).await.map_err(|e| Fail::internal("file read", e.kind()))?;
    Ok(respond(&file.name, &file.mime, bytes))
}

/// Shown in the page, never run: the sandbox stops anything active inside it. A file never changes, so it caches.
pub fn respond(name: &str, mime: &str, bytes: Vec<u8>) -> Response {
    let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || " .-_".contains(c) { c } else { '_' }).collect();
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_DISPOSITION, format!("inline; filename=\"{safe}\""))
        .header(header::CACHE_CONTROL, "private, max-age=86400")
        .header(header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'; img-src 'self' data:; object-src 'self'; frame-ancestors 'self'")
        .body(Body::from(bytes))
        .expect("the header values are plain ASCII")
}
