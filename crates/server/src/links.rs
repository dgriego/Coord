//! Private links to copy and send. The token rides after a `#`, which browsers never send to a
//! server, so it can't end up in a log.
use crate::app::{Ctx, hash_token};
use crate::db::{new_id, now};
use crate::error::Res;
use coord_core::types::{At, Id, LinkAudience, ShareLink};
use rusqlite::OptionalExtension;

/// The live link for this target, made on first use.
pub async fn ensure(ctx: &Ctx, studio: &Id, audience: LinkAudience, target: &Id) -> Res<ShareLink> {
    if let Some(link) = find(ctx, studio, audience, target).await? {
        return Ok(link);
    }
    let id = new_id();
    let row = (id.clone(), hash_token(&ctx.link_token(&id)), studio.clone(), audience.as_str(), target.clone());
    // Two people can ask at the same moment. The first link stays.
    let made = ctx.control.write(move |c| Ok(c.execute("INSERT OR IGNORE INTO links (id, token_hash, studio_id, audience, target_id) VALUES (?, ?, ?, ?, ?)", row)?)).await?;
    match find(ctx, studio, audience, target).await? {
        Some(first) if made == 0 => Ok(first),
        _ => Ok(show(ctx, id, audience, None)),
    }
}

pub async fn find(ctx: &Ctx, studio: &Id, audience: LinkAudience, target: &Id) -> Res<Option<ShareLink>> {
    let key = (studio.clone(), audience.as_str(), target.clone());
    let row = ctx.control.read(move |c| {
        Ok(c.prepare_cached("SELECT id, opened FROM links WHERE studio_id = ? AND audience = ? AND target_id = ? AND revoked IS NULL")?
            .query_row(key, |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Option<i64>>(1)?))).optional()?)
    }).await?;
    Ok(row.map(|(id, opened)| show(ctx, id, audience, opened)))
}

/// Turns the live link off. The next `ensure` makes a different one.
pub async fn turn_off(ctx: &Ctx, studio: &Id, audience: LinkAudience, target: &Id) -> Res<()> {
    let key = (now().0, studio.clone(), audience.as_str(), target.clone());
    ctx.control.write(move |c| {
        c.execute("UPDATE links SET revoked = ? WHERE studio_id = ? AND audience = ? AND target_id = ? AND revoked IS NULL", key)?;
        Ok(())
    }).await
}

fn show(ctx: &Ctx, id: Id, audience: LinkAudience, opened: Option<i64>) -> ShareLink {
    ShareLink { url: format!("{}/open#{}", ctx.public_url, ctx.link_token(&id)), id, audience, opened: opened.map(At), active: true }
}
