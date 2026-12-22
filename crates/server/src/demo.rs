//! A sample studio with believable work in progress. All names are made up.
//! It is built with the same functions the app uses, so nothing in it could not have happened.
mod busy;
mod hillside;
mod seed;
mod setup;
mod swatch;

use crate::app::Ctx;
use crate::db::{new_id, now};
use crate::error::Res;
use crate::routes::auth::password_hash;
use coord_core::types::Id;
use rusqlite::OptionalExtension;
use seed::Seed;

const PASSWORD: &str = "demo studio 2026";
const PEOPLE: [(&str, &str); 3] = [("sam@example.com", "sees everything"), ("jo@example.com", "a designer"), ("lee@example.com", "an assistant who can't see costs")];

/// Does nothing when it was already made, so work done in it stays.
pub async fn seed(ctx: &Ctx) -> Res<()> {
    let there = ctx.control.read(|c| Ok(c.query_row("SELECT 1 FROM users WHERE email = ?", [PEOPLE[0].0], |_| Ok(())).optional()?.is_some())).await?;
    if !there {
        let (studio, people) = (new_id(), [new_id(), new_id(), new_id()]);
        ctx.studio(&studio)?.write_now(|c| build(&Seed::new(c, ctx, &studio, &people)?))?;
        // Last, so a studio that couldn't be finished is never signed in to.
        let hash = password_hash(PASSWORD)?;
        ctx.control.write_now(|c| {
            c.execute("INSERT INTO studios (id, created) VALUES (?, ?)", (&studio, now().0))?;
            for ((email, _), id) in PEOPLE.iter().zip(&people) {
                c.execute("INSERT INTO users (id, studio_id, email, password_hash) VALUES (?, ?, ?, ?)", (id, &studio, email, &hash))?;
            }
            Ok(())
        })?;
    }
    println!("Sign in to the demo studio with the password \"{PASSWORD}\":");
    for (email, who) in PEOPLE {
        println!("  {email:<18} {who}");
    }
    Ok(())
}

fn build(s: &Seed) -> Res<()> {
    let shop: setup::Shop = setup::studio(s)?;
    hillside::build(s, &shop)?;
    busy::build(s, &shop)?;
    setup::studio_tasks(s)
}

/// Finds an id by name.
type Named = std::collections::HashMap<&'static str, Id>;
