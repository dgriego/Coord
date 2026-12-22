//! Links for people outside the studio: a client's page, a vendor's PO, a contractor's schedules.
use crate::access::{Actor, Api, Body, Who, link_cookie};
use crate::app::{Ctx, hash_token};
use crate::db::now;
use crate::error::{Fail, Res};
use crate::links;
use crate::routes::auth::set_cookie;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header::SET_COOKIE};
use axum::response::{AppendHeaders, IntoResponse};
use coord_core::types::*;
use rusqlite::OptionalExtension;

pub fn routes(api: Api) -> Api {
    api.post("/api/public/open", Who::Anyone, open)
        .get("/api/links/{audience}/{target}", Who::Member, find)
        .post("/api/links/{audience}/{target}", Who::Member, make)
        .delete("/api/links/{audience}/{target}", Who::Member, turn_off)
}

/// Swaps the token for a cookie that only works for this link, so the page can load its files.
async fn open(State(ctx): State<Ctx>, Body(b): Body<OpenIn>) -> Res<impl IntoResponse> {
    let hash = hash_token(&b.token);
    let found = ctx.control.write(move |c| {
        Ok(c.query_row("UPDATE links SET opened = ? WHERE token_hash = ? AND revoked IS NULL RETURNING id, audience", (now().0, hash), |r| Ok((r.get::<_, Id>(0)?, r.get::<_, String>(1)?))).optional()?)
    }).await?;
    let (link_id, audience) = found.ok_or_else(|| Fail::new(StatusCode::NOT_FOUND, "link_off", "This link isn't active. Ask the studio for a new one."))?;
    let audience = audience.parse().map_err(|_| Fail::internal("link", "unknown audience"))?;
    let cookie = set_cookie(&ctx, &link_cookie(&link_id), &b.token, &format!("/api/public/{link_id}"), 86_400 * 30);
    Ok((AppendHeaders([(SET_COOKIE, cookie)]), Json(Opened { link_id, audience })))
}

type LinkPath = Path<(String, Id)>;

/// The audience, once the target is known to be in this studio.
async fn check(actor: &Actor, audience: &str, target: &Id) -> Res<LinkAudience> {
    let audience: LinkAudience = audience.parse().map_err(|_| Fail::not_found())?;
    let id = target.clone();
    actor.db.read(move |c| {
        let sql = match audience {
            LinkAudience::Vendor => "SELECT 1 FROM pos WHERE id = ? AND status <> 'draft'",
            LinkAudience::Client | LinkAudience::Trade => "SELECT 1 FROM projects WHERE id = ?",
        };
        Ok(c.prepare_cached(sql)?.query_row([id], |_| Ok(()))?)
    }).await?;
    // A PO shows what the studio pays.
    if audience == LinkAudience::Vendor && !actor.sees_costs {
        return Err(Fail::forbidden());
    }
    Ok(audience)
}

async fn find(State(ctx): State<Ctx>, actor: Actor, Path((audience, target)): LinkPath) -> Res<Json<Option<ShareLink>>> {
    let audience = check(&actor, &audience, &target).await?;
    Ok(Json(links::find(&ctx, &actor.studio_id, audience, &target).await?))
}

async fn make(State(ctx): State<Ctx>, actor: Actor, Path((audience, target)): LinkPath) -> Res<Json<ShareLink>> {
    let audience = check(&actor, &audience, &target).await?;
    Ok(Json(links::ensure(&ctx, &actor.studio_id, audience, &target).await?))
}

async fn turn_off(State(ctx): State<Ctx>, actor: Actor, Path((audience, target)): LinkPath) -> Res<StatusCode> {
    let audience = check(&actor, &audience, &target).await?;
    links::turn_off(&ctx, &actor.studio_id, audience, &target).await?;
    Ok(StatusCode::NO_CONTENT)
}
