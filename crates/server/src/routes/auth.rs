//! Signing in, the team, and studio settings.
use crate::access::{Actor, Api, Body, SESSION_COOKIE, Who, cookie};
use crate::app::{Ctx, hash_token};
use crate::check;
use crate::db::{new_id, now, random_text, today};
use crate::error::{Fail, Res};
use crate::model::word;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header::SET_COOKIE};
use axum::response::{AppendHeaders, IntoResponse};
use coord_core::types::*;
use rusqlite::{Connection, OptionalExtension, Row, Transaction};

const DAY: i64 = 86_400;
const SESSION_DAYS: i64 = 30;
const INVITE_DAYS: i64 = 7;
const COLORS: &[&str] = &["#3559c7", "#2f7d4f", "#b4532a", "#7a5ba8", "#0e8a9a", "#a8743a", "#a4476b", "#5d6b7a"];
const STARTER_COLUMNS: &[(&str, &str, OrderStage)] = &[
    ("To order", "#a1a1aa", OrderStage::ToOrder), ("Sent", "#3559c7", OrderStage::Sent), ("Acknowledged", "#6d5bd0", OrderStage::Acknowledged),
    ("In production", "#b7791f", OrderStage::Making), ("Shipped", "#0e8a9a", OrderStage::Shipped), ("Received", "#2f7d4f", OrderStage::Received),
    ("Installed", "#7b8b69", OrderStage::Installed),
];

pub fn routes(api: Api) -> Api {
    api.post("/api/signup", Who::Anyone, signup)
        .post("/api/login", Who::Anyone, login)
        .post("/api/password", Who::Member, change_password)
        .post("/api/logout", Who::Anyone, logout)
        .post("/api/invite/look", Who::Anyone, look)
        .post("/api/join", Who::Anyone, join)
        .get("/api/me", Who::Member, me)
        .patch("/api/studio", Who::Owner, patch_studio)
        .delete("/api/studio", Who::Owner, delete_studio)
        .get("/api/invites", Who::Owner, invites)
        .post("/api/invites", Who::Owner, invite)
        .delete("/api/invites/{id}", Who::Owner, uninvite)
        .patch("/api/people/{id}", Who::Member, patch_person)
}

type SignedIn = (AppendHeaders<[(axum::http::HeaderName, String); 1]>, StatusCode);

async fn signup(State(ctx): State<Ctx>, Body(b): Body<SignupIn>) -> Res<SignedIn> {
    let (studio_name, person, email) = (check::name("studio_name", &b.studio_name)?, check::name("name", &b.name)?, email(&b.email)?);
    let tz = jiff::tz::TimeZone::get(&b.tz).map_or("America/New_York".into(), |_| b.tz);
    let hash = hash_password(&ctx, b.password).await?;
    let (studio_id, user_id) = (new_id(), new_id());
    let row = (user_id.clone(), studio_id.clone(), email, hash);
    ctx.control.write(move |c| {
        c.execute("INSERT INTO studios (id, created) VALUES (?, ?)", (&row.1, now().0))?;
        add_user(c, row)
    }).await?;
    let id = user_id.clone();
    ctx.studio(&studio_id)?.write(move |c| {
        start_studio(c, &studio_name, &tz)?;
        add_person(c, &id, &person, "Owner", true, true)
    }).await?;
    start_session(&ctx, user_id, studio_id).await
}

/// An empty studio, ready for its first person.
pub fn start_studio(c: &Transaction, name: &str, tz: &str) -> Res<()> {
    c.execute("INSERT INTO studio (one, name, tz) VALUES (1, ?, ?)", (name, tz))?;
    for (i, (name, color, stage)) in STARTER_COLUMNS.iter().enumerate() {
        c.execute("INSERT INTO board_columns (id, name, color, stage, builtin, position) VALUES (?, ?, ?, ?, 1, ?)", (new_id(), name, color, stage.as_str(), i * 10))?;
    }
    Ok(())
}

pub fn add_person(c: &Transaction, id: &str, name: &str, title: &str, owner: bool, sees_costs: bool) -> Res<()> {
    let n: usize = c.query_row("SELECT COUNT(*) FROM people", [], |r| r.get(0))?;
    c.execute("INSERT INTO people (id, name, title, color, owner, sees_costs) VALUES (?, ?, ?, ?, ?, ?)", (id, name, title, COLORS[n % COLORS.len()], owner, owner || sees_costs))?;
    Ok(())
}

fn add_user(c: &Transaction, row: (Id, Id, String, String)) -> Res<()> {
    let taken = c.query_row("SELECT 1 FROM users WHERE email = ?", [&row.2], |_| Ok(())).optional()?.is_some();
    if taken {
        return Err(Fail::field("email", "That email already has an account. Sign in instead."));
    }
    c.execute("INSERT INTO users (id, studio_id, email, password_hash) VALUES (?, ?, ?, ?)", row)?;
    Ok(())
}

async fn login(State(ctx): State<Ctx>, Body(b): Body<LoginIn>) -> Res<SignedIn> {
    let wrong = || Fail::field("password", "That email and password don't match.");
    let email = b.email.trim().to_lowercase();
    // The hash keeps emails out of this table too.
    let key = hash_token(&email);
    let mine = key.clone();
    let user = ctx.control.write(move |c| {
        c.execute("DELETE FROM attempts WHERE at < ?", [now().0 - 900])?;
        let tries: u32 = c.query_row("SELECT COUNT(*) FROM attempts WHERE key = ?", [&key], |r| r.get(0))?;
        // A refused try isn't counted, so someone who keeps guessing can't keep the owner out for good.
        if tries >= 10 {
            return Ok(Err(Fail::new(StatusCode::TOO_MANY_REQUESTS, "slow_down", "Too many tries. Wait 15 minutes, then try again.")));
        }
        c.execute("INSERT INTO attempts (key, at) VALUES (?, ?)", (&key, now().0))?;
        Ok(Ok(c.query_row("SELECT id, studio_id, password_hash FROM users WHERE email = ?", [email], |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?, r.get::<_, String>(2)?))).optional()?))
    }).await??;
    // Always verify against something, so timing doesn't say whether the email exists.
    const NOBODY: &str = "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHRzb21lc2FsdA$8NbCSYx+J6fBHbFJd4s0RCPzFMSZlx0NvEfrhS+3kMg";
    let hash = user.as_ref().map_or(NOBODY.to_owned(), |u| u.2.clone());
    let ok = matches(&ctx, b.password, hash).await;
    let (id, studio, _) = user.filter(|_| ok).ok_or_else(wrong)?;
    ctx.control.write(move |c| Ok(c.execute("DELETE FROM attempts WHERE key = ?", [mine])?)).await?;
    start_session(&ctx, id, studio).await
}

/// Needs the current password, so an unlocked laptop isn't enough. Everywhere else is signed out.
async fn change_password(State(ctx): State<Ctx>, actor: Actor, headers: HeaderMap, Body(b): Body<PasswordIn>) -> Res<StatusCode> {
    let (id, key) = (actor.id.clone(), hash_token(&actor.id));
    let hash: String = ctx.control.write(move |c| {
        c.execute("DELETE FROM attempts WHERE at < ?", [now().0 - 900])?;
        let tries: u32 = c.query_row("SELECT COUNT(*) FROM attempts WHERE key = ?", [&key], |r| r.get(0))?;
        if tries >= 10 {
            return Err(Fail::new(StatusCode::TOO_MANY_REQUESTS, "slow_down", "Too many tries. Wait 15 minutes, then try again."));
        }
        c.execute("INSERT INTO attempts (key, at) VALUES (?, ?)", (&key, now().0))?;
        Ok(c.query_row("SELECT password_hash FROM users WHERE id = ?", [id], |r| r.get(0))?)
    }).await?;
    if !matches(&ctx, b.current, hash).await {
        return Err(Fail::field("current", "That isn't your current password."));
    }
    let new = hash_password(&ctx, b.password).await?;
    let here = cookie(&headers, SESSION_COOKIE).map(hash_token).unwrap_or_default();
    ctx.control.write(move |c| {
        c.execute("UPDATE users SET password_hash = ? WHERE id = ?", (new, &actor.id))?;
        c.execute("DELETE FROM attempts WHERE key = ?", [hash_token(&actor.id)])?;
        Ok(c.execute("DELETE FROM sessions WHERE user_id = ? AND token_hash <> ?", (&actor.id, here))?)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn matches(ctx: &Ctx, password: String, hash: String) -> bool {
    let _turn = ctx.passwords.acquire().await;
    crate::work::off(move || PasswordHash::new(&hash).is_ok_and(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())).await.unwrap_or(false)
}

async fn start_session(ctx: &Ctx, user: Id, studio: Id) -> Res<SignedIn> {
    let token = random_text(48);
    let row = (hash_token(&token), user, studio, now().0 + SESSION_DAYS * DAY);
    ctx.control.write(move |c| {
        c.execute("DELETE FROM sessions WHERE expires < ?", [now().0])?;
        c.execute("INSERT INTO sessions (token_hash, user_id, studio_id, expires) VALUES (?, ?, ?, ?)", row)?;
        Ok(())
    }).await?;
    Ok((AppendHeaders([(SET_COOKIE, set_cookie(ctx, SESSION_COOKIE, &token, "/", SESSION_DAYS * DAY))]), StatusCode::NO_CONTENT))
}

pub fn set_cookie(ctx: &Ctx, name: &str, value: &str, path: &str, age: i64) -> String {
    let secure = if ctx.secure() { "; Secure" } else { "" };
    format!("{name}={value}; Path={path}; Max-Age={age}; HttpOnly; SameSite=Lax{secure}")
}

async fn logout(State(ctx): State<Ctx>, headers: HeaderMap) -> Res<SignedIn> {
    if let Some(hash) = cookie(&headers, SESSION_COOKIE).map(hash_token) {
        ctx.control.write(move |c| Ok(c.execute("DELETE FROM sessions WHERE token_hash = ?", [hash])?)).await?;
    }
    Ok((AppendHeaders([(SET_COOKIE, set_cookie(&ctx, SESSION_COOKIE, "", "/", 0))]), StatusCode::NO_CONTENT))
}

async fn me(actor: Actor) -> Res<Json<Me>> {
    let (db, who) = (actor.db.clone(), actor);
    let me = db.read(move |c| {
        let people = people(c)?;
        let person = people.iter().find(|p| p.id == who.id).cloned().ok_or_else(Fail::signed_out)?;
        let timer = c.prepare_cached("SELECT project_id, task, started FROM timers WHERE person_id = ?")?
            .query_row([&who.id], |r| Ok(Timer { project_id: r.get(0)?, task: r.get(1)?, started: At(r.get(2)?) })).optional()?;
        Ok(Me { person, studio: studio(c, who.sees_costs)?, people, timer, today: today(c)? })
    }).await?;
    Ok(Json(me))
}

pub fn studio(c: &Connection, sees_costs: bool) -> Res<Studio> {
    Ok(c.prepare_cached("SELECT * FROM studio")?.query_row([], |r| {
        Ok(Studio {
            name: r.get("name")?, address: r.get("address")?, ship_to: r.get("ship_to")?, tz: r.get("tz")?, billing: word(r, "billing")?,
            upfront_name: r.get("upfront_name")?, upfront_default: Cents(r.get("upfront_default")?), rate: Cents(r.get("rate")?),
            markup: if sees_costs { Some(Ppm(r.get("markup")?)) } else { None }, tax: Ppm(r.get("tax")?), increment_min: r.get("increment_min")?,
            pay_instructions: r.get("pay_instructions")?, ack_days: r.get("ack_days")?, proposal_days: r.get("proposal_days")?,
        })
    })?)
}

pub fn people(c: &Connection) -> Res<Vec<Person>> {
    let row = |r: &Row| Ok(Person { id: r.get("id")?, name: r.get("name")?, title: r.get("title")?, color: r.get("color")?, owner: r.get("owner")?, sees_costs: r.get("sees_costs")?, active: r.get("active")? });
    Ok(c.prepare_cached("SELECT * FROM people ORDER BY rowid")?.query_map([], row)?.collect::<Result<_, _>>()?)
}

async fn patch_studio(actor: Actor, Body(b): Body<StudioPatch>) -> Res<Json<Studio>> {
    let tz = b.tz.map(|tz| jiff::tz::TimeZone::get(&tz).map(|_| tz).map_err(|_| Fail::field("tz", "Pick a time zone."))).transpose()?;
    if b.increment_min.is_some_and(|m| !(1..=60).contains(&m)) {
        return Err(Fail::field("increment_min", "Use 1 to 60 minutes."));
    }
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let upfront_name = b.upfront_name.map(|s| check::name("upfront_name", &s)).transpose()?;
    let text = |f, v: Option<String>| v.map(|s| check::text(f, &s, 1000)).transpose();
    let (address, ship_to, pay) = (text("address", b.address)?, text("ship_to", b.ship_to)?, text("pay_instructions", b.pay_instructions)?);
    let upfront = b.upfront_default.map(|v| check::cents("upfront_default", v)).transpose()?;
    let rate = b.rate.map(|v| check::cents("rate", v)).transpose()?;
    let markup = b.markup.map(|v| check::ppm("markup", v)).transpose()?;
    let tax = b.tax.map(|v| check::ppm("tax", v)).transpose()?;
    let days = |f, v: Option<u32>| v.map(|n| check::count(f, n)).transpose();
    let (ack, proposal) = (days("ack_days", b.ack_days)?, days("proposal_days", b.proposal_days)?);
    let billing = b.billing.map(BillingMode::as_str);
    let out = actor.db.write(move |c| {
        c.execute(
            "UPDATE studio SET name = COALESCE(?, name), address = COALESCE(?, address), ship_to = COALESCE(?, ship_to), tz = COALESCE(?, tz),
             billing = COALESCE(?, billing), upfront_name = COALESCE(?, upfront_name), upfront_default = COALESCE(?, upfront_default), rate = COALESCE(?, rate),
             markup = COALESCE(?, markup), tax = COALESCE(?, tax), increment_min = COALESCE(?, increment_min), pay_instructions = COALESCE(?, pay_instructions),
             ack_days = COALESCE(?, ack_days), proposal_days = COALESCE(?, proposal_days)",
            (name, address, ship_to, tz, billing, upfront_name, upfront, rate, markup, tax, b.increment_min, pay, ack, proposal),
        )?;
        studio(c, true)
    }).await?;
    Ok(Json(out))
}

/// Deletes the studio and everything in it: accounts, links, files and data.
async fn delete_studio(State(ctx): State<Ctx>, actor: Actor) -> Res<StatusCode> {
    let id = actor.studio_id.clone();
    ctx.control.write(move |c| {
        c.execute("DELETE FROM sessions WHERE studio_id = ?", [&id])?;
        c.execute("DELETE FROM studios WHERE id = ?", [&id])?;
        Ok(())
    }).await?;
    ctx.delete_studio(&actor.studio_id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn invites(State(ctx): State<Ctx>, actor: Actor) -> Res<Json<Vec<Invite>>> {
    let list = ctx.control.read(move |c| {
        // The address can't be shown again, only its hash is kept. Remove and invite again for a new one.
        let row = |r: &Row| Ok(Invite { id: r.get(0)?, name: r.get(1)?, url: String::new(), expires: At(r.get(2)?) });
        Ok(c.prepare_cached("SELECT id, name, expires FROM invites WHERE studio_id = ? AND expires > ?")?.query_map((actor.studio_id, now().0), row)?.collect::<Result<_, _>>()?)
    }).await?;
    Ok(Json(list))
}

async fn invite(State(ctx): State<Ctx>, actor: Actor, Body(b): Body<InviteIn>) -> Res<Json<Invite>> {
    let (name, title) = (check::name("name", &b.name)?, check::text("title", &b.title, 100)?);
    let (id, token, expires) = (new_id(), random_text(48), now().0 + INVITE_DAYS * DAY);
    let row = (hash_token(&token), id.clone(), actor.studio_id, name.clone(), title, b.owner, b.sees_costs, expires);
    ctx.control.write(move |c| Ok(c.execute("INSERT INTO invites (token_hash, id, studio_id, name, title, owner, sees_costs, expires) VALUES (?, ?, ?, ?, ?, ?, ?, ?)", row)?)).await?;
    Ok(Json(Invite { id, name, url: format!("{}/join#{token}", ctx.public_url), expires: At(expires) }))
}

async fn uninvite(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>) -> Res<StatusCode> {
    ctx.control.write(move |c| Ok(c.execute("DELETE FROM invites WHERE id = ? AND studio_id = ?", (id, actor.studio_id))?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn bad_invite() -> Fail {
    Fail::new(StatusCode::NOT_FOUND, "invite_off", "This invitation has been used or has expired. Ask for a new one.")
}

async fn look(State(ctx): State<Ctx>, Body(b): Body<OpenIn>) -> Res<Json<InviteInfo>> {
    let (studio_id, name) = ctx.control.read(move |c| {
        c.query_row("SELECT studio_id, name FROM invites WHERE token_hash = ? AND expires > ?", (hash_token(&b.token), now().0), |r| Ok((r.get::<_, Id>(0)?, r.get(1)?)))
            .optional()?.ok_or_else(bad_invite)
    }).await?;
    let studio_name = ctx.studio(&studio_id)?.read(|c| Ok(c.query_row("SELECT name FROM studio", [], |r| r.get(0))?)).await?;
    Ok(Json(InviteInfo { studio_name, name }))
}

async fn join(State(ctx): State<Ctx>, Body(b): Body<JoinIn>) -> Res<SignedIn> {
    let (name, email) = (check::name("name", &b.name)?, email(&b.email)?);
    let hash = hash_password(&ctx, b.password).await?;
    let id = new_id();
    let user_id = id.clone();
    let (studio, title, owner, sees) = ctx.control.write(move |c| {
        let found = c.query_row("DELETE FROM invites WHERE token_hash = ? AND expires > ? RETURNING studio_id, title, owner, sees_costs", (hash_token(&b.token), now().0),
            |r| Ok((r.get::<_, Id>(0)?, r.get::<_, String>(1)?, r.get::<_, bool>(2)?, r.get::<_, bool>(3)?))).optional()?.ok_or_else(bad_invite)?;
        add_user(c, (user_id, found.0.clone(), email, hash))?;
        Ok(found)
    }).await?;
    let person = id.clone();
    ctx.studio(&studio)?.write(move |c| add_person(c, &person, &name, &title, owner, sees)).await?;
    start_session(&ctx, id, studio).await
}

/// Anyone can change their own name, title and color. Only an owner changes what others can do.
async fn patch_person(State(ctx): State<Ctx>, actor: Actor, Path(id): Path<Id>, Body(b): Body<PersonPatch>) -> Res<impl IntoResponse> {
    let power = b.owner.is_some() || b.sees_costs.is_some() || b.active.is_some();
    if !actor.owner && (power || id != actor.id) {
        return Err(Fail::forbidden());
    }
    let name = b.name.map(|s| check::name("name", &s)).transpose()?;
    let title = b.title.map(|s| check::text("title", &s, 100)).transpose()?;
    let color = b.color.map(|s| check::color("color", &s)).transpose()?;
    let target = id.clone();
    let list = actor.db.write(move |c| {
        let n = c.execute("UPDATE people SET name = COALESCE(?, name), title = COALESCE(?, title), color = COALESCE(?, color), owner = COALESCE(?, owner), sees_costs = COALESCE(?, sees_costs), active = COALESCE(?, active) WHERE id = ?",
            (name, title, color, b.owner, b.sees_costs, b.active, &target))?;
        if n == 0 {
            return Err(Fail::not_found());
        }
        let owners: u32 = c.query_row("SELECT COUNT(*) FROM people WHERE owner AND active", [], |r| r.get(0))?;
        if owners == 0 {
            return Err(Fail::conflict("A studio needs at least one owner."));
        }
        people(c)
    }).await?;
    if b.active == Some(false) {
        // Signed out everywhere, and the account is gone. Their name stays on past work.
        ctx.control.write(move |c| Ok(c.execute("DELETE FROM users WHERE id = ?", [id])?)).await?;
    }
    Ok(Json(list))
}

fn email(s: &str) -> Res<String> {
    let s = s.trim().to_lowercase();
    let ok = s.len() <= 254 && s.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.')) && !s.contains(char::is_whitespace);
    if ok { Ok(s) } else { Err(Fail::field("email", "That email doesn't look right.")) }
}

async fn hash_password(ctx: &Ctx, password: String) -> Res<String> {
    if password.chars().count() < 10 {
        return Err(Fail::field("password", "Use at least 10 characters. A short sentence works well."));
    }
    if password.len() > 200 {
        return Err(Fail::field("password", "Keep this under 200 characters."));
    }
    let _turn = ctx.passwords.acquire().await;
    crate::work::off(move || password_hash(&password)).await.unwrap_or_else(|_| Err(Fail::internal("password", "panicked")))
}

pub fn password_hash(password: &str) -> Res<String> {
    Argon2::default().hash_password(password.as_bytes()).map(|h| h.to_string()).map_err(|e| Fail::internal("password", e))
}
