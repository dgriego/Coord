//! The signed contract: made once, from what was frozen when it was sent.
use crate::app::Ctx;
use crate::db::{Db, zone};
use crate::error::{Fail, Res};
use crate::routes::files;
use coord_core::types::*;
use coord_paper::{Signing, show};
use rusqlite::{Connection, OptionalExtension};
use std::collections::BTreeMap;

/// Everything the contract said when the client got it. Nothing that changes later can reach it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Snapshot { pub file: Id, pub fields: Vec<ContractField>, pub values: BTreeMap<String, String> }

pub fn snapshot(text: Option<&str>) -> Option<Snapshot> {
    text.and_then(|t| serde_json::from_str(t).ok())
}

/// The day where the studio is, and the moment in UTC, as people write them.
pub fn moments(c: &Connection, at: At) -> Res<(Day, String)> {
    let when = jiff::Timestamp::from_second(at.0).map_err(|_| Fail::internal("time", "out of range"))?;
    let utc = when.to_zoned_datetime(jiff::tz::TimeZone::UTC);
    Ok((when.to_zoned_datetime(zone(c)?).date().to_string(), format!("{}, {} UTC", show::long_day(&utc.date().to_string()), utc.strftime("%H:%M"))))
}

struct Wanted { snapshot: Snapshot, signing: Signing, name: String }

/// The signed copy, made the first time someone asks. `None` until it's signed, and for one signed elsewhere.
pub async fn file(ctx: &Ctx, db: &Db, studio: &Id, project: &Id) -> Res<Option<Id>> {
    let id = project.clone();
    let wanted = match db.read(move |c| wanted(c, &id)).await? {
        Ok(ready) => return Ok(ready),
        Err(wanted) => *wanted,
    };
    let original = tokio::fs::read(ctx.file_path(studio, &wanted.snapshot.file)).await.map_err(|e| Fail::internal("file read", e.kind()))?;
    let Wanted { snapshot, signing, name } = wanted;
    let pdf = tokio::task::spawn_blocking(move || coord_paper::signed_contract(&original, &snapshot.fields, &snapshot.values, &signing)).await
        .map_err(|_| Fail::internal("contract", "panicked"))?.map_err(|e| Fail::internal("contract", e))?;
    let made = files::store(ctx, db, studio, &name, pdf.into(), false).await?.id;
    let project = project.clone();
    // Two people can ask at the same moment. The first copy stays.
    let kept = db.write(move |c| {
        Ok(c.query_row("UPDATE projects SET contract_signed_file = COALESCE(contract_signed_file, ?) WHERE id = ? RETURNING contract_signed_file", (made, project), |r| r.get(0))?)
    }).await?;
    Ok(Some(kept))
}

/// `Ok` when there is nothing to make.
fn wanted(c: &Connection, project: &Id) -> Res<Result<Option<Id>, Box<Wanted>>> {
    let row = c.prepare_cached("SELECT p.*, s.name AS studio FROM projects p, studio s WHERE p.id = ?")?.query_row([project], |r| {
        Ok((r.get::<_, Option<Id>>("contract_signed_file")?, r.get::<_, Option<String>>("contract_snapshot")?, r.get::<_, Option<i64>>("contract_signed")?, r.get::<_, String>("contract_signed_by")?, r.get::<_, String>("studio")?, r.get::<_, String>("name")?))
    }).optional()?;
    let (file, frozen, signed, by, studio, name) = row.ok_or_else(Fail::not_found)?;
    let (None, Some(snapshot), Some(signed)) = (&file, snapshot(frozen.as_deref()), signed) else { return Ok(Ok(file)) };
    let (day, at) = moments(c, At(signed))?;
    Ok(Err(Box::new(Wanted { snapshot, signing: Signing { studio, name: by, day: show::long_day(&day), at }, name: format!("{name} contract, signed.pdf") })))
}
