//! Who can reach what. A route can't be added without saying who it's for, and the check runs
//! before its handler does.
use crate::app::{Ctx, hash_token};
use crate::db::{Db, now};
use crate::error::{Fail, Res};
use axum::extract::{FromRequest, FromRequestParts, Request, State};
use axum::handler::Handler;
use axum::http::{HeaderMap, Method, header::COOKIE, request::Parts};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use axum::routing::{MethodFilter, on};
use axum::{Json, Router};
use coord_core::types::{Id, LinkAudience};
use rusqlite::OptionalExtension;

pub const SESSION_COOKIE: &str = "coord";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Anyone. Signing in, opening a link.
    Anyone,
    /// Anyone in the studio.
    Member,
    /// People in the studio who see costs.
    Costs,
    Owner,
    /// Someone outside, holding this kind of share link. The path is `/api/public/{link}/…`.
    Link(LinkAudience),
    /// Any kind of share link.
    AnyLink,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub method: Method,
    pub path: &'static str,
    pub who: Who,
}

pub struct Api {
    ctx: Ctx,
    pub router: Router<Ctx>,
    pub routes: Vec<Route>,
}

impl Api {
    pub fn new(ctx: Ctx) -> Self {
        Self { ctx, router: Router::new(), routes: vec![] }
    }
    fn add<H: Handler<T, Ctx>, T: 'static>(mut self, method: Method, path: &'static str, who: Who, h: H) -> Self {
        let filter = MethodFilter::try_from(method.clone()).expect("a plain HTTP method");
        self.router = self.router.route(path, on(filter, h).layer(from_fn_with_state((self.ctx.clone(), who), guard)));
        self.routes.push(Route { method, path, who });
        self
    }
    pub fn get<H: Handler<T, Ctx>, T: 'static>(self, path: &'static str, who: Who, h: H) -> Self {
        self.add(Method::GET, path, who, h)
    }
    pub fn post<H: Handler<T, Ctx>, T: 'static>(self, path: &'static str, who: Who, h: H) -> Self {
        self.add(Method::POST, path, who, h)
    }
    pub fn patch<H: Handler<T, Ctx>, T: 'static>(self, path: &'static str, who: Who, h: H) -> Self {
        self.add(Method::PATCH, path, who, h)
    }
    pub fn put<H: Handler<T, Ctx>, T: 'static>(self, path: &'static str, who: Who, h: H) -> Self {
        self.add(Method::PUT, path, who, h)
    }
    pub fn delete<H: Handler<T, Ctx>, T: 'static>(self, path: &'static str, who: Who, h: H) -> Self {
        self.add(Method::DELETE, path, who, h)
    }
}

/// Someone in the studio, signed in.
#[derive(Clone)]
pub struct Actor {
    pub db: Db,
    pub studio_id: Id,
    pub id: Id,
    pub name: String,
    pub owner: bool,
    pub sees_costs: bool,
}

/// Someone outside, holding a share link. Can only reach what the link points at.
#[derive(Clone)]
pub struct Guest {
    pub db: Db,
    pub studio_id: Id,
    pub audience: LinkAudience,
    /// The project, or the PO for a vendor.
    pub target_id: Id,
}

async fn guard(State((ctx, who)): State<(Ctx, Who)>, mut req: Request, next: Next) -> Res<Response> {
    // Browsers don't let another site send this header, so it stops forged requests.
    if req.method() != Method::GET && !req.headers().contains_key("x-coord") {
        return Err(Fail::forbidden());
    }
    match who {
        Who::Anyone => {}
        Who::Member | Who::Costs | Who::Owner => {
            let actor = signed_in(&ctx, req.headers()).await?;
            let allowed = match who {
                Who::Owner => actor.owner,
                Who::Costs => actor.sees_costs,
                _ => true,
            };
            if !allowed {
                return Err(Fail::forbidden());
            }
            req.extensions_mut().insert(actor);
        }
        Who::Link(_) | Who::AnyLink => {
            let link_id = req.uri().path().split('/').nth(3).unwrap_or_default().to_owned();
            let guest = holding_link(&ctx, req.headers(), link_id).await?;
            if let Who::Link(audience) = who
                && audience != guest.audience
            {
                return Err(Fail::forbidden());
            }
            req.extensions_mut().insert(guest);
        }
    }
    Ok(next.run(req).await)
}

async fn signed_in(ctx: &Ctx, headers: &HeaderMap) -> Res<Actor> {
    let hash = hash_token(cookie(headers, SESSION_COOKIE).ok_or_else(Fail::signed_out)?);
    let found = ctx.control.read(move |c| {
        Ok(c.prepare_cached("SELECT user_id, studio_id FROM sessions WHERE token_hash = ? AND expires > ?")?
            .query_row((hash, now().0), |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?))).optional()?)
    }).await?;
    let (id, studio_id) = found.ok_or_else(Fail::signed_out)?;
    let db = ctx.studio(&studio_id)?;
    let person = db.clone().read(move |c| {
        Ok(c.prepare_cached("SELECT id, name, owner, owner OR sees_costs FROM people WHERE id = ? AND active")?
            .query_row([id], |r| Ok(Actor { db, studio_id, id: r.get(0)?, name: r.get(1)?, owner: r.get(2)?, sees_costs: r.get(3)? })).optional()?)
    }).await?;
    person.ok_or_else(Fail::signed_out)
}

pub fn link_cookie(link_id: &str) -> String {
    format!("cl_{link_id}")
}

async fn holding_link(ctx: &Ctx, headers: &HeaderMap, link_id: Id) -> Res<Guest> {
    let gone = || Fail::new(axum::http::StatusCode::UNAUTHORIZED, "link_off", "This link isn't active. Ask the studio for a new one.");
    let hash = hash_token(cookie(headers, &link_cookie(&link_id)).ok_or_else(gone)?);
    let found = ctx.control.read(move |c| {
        Ok(c.prepare_cached("SELECT studio_id, audience, target_id FROM links WHERE id = ? AND token_hash = ? AND revoked IS NULL")?
            .query_row((link_id, hash), |r| Ok((r.get::<_, Id>(0)?, r.get::<_, String>(1)?, r.get::<_, Id>(2)?))).optional()?)
    }).await?;
    let (studio_id, audience, target_id) = found.ok_or_else(gone)?;
    let audience = audience.parse().map_err(|_| gone())?;
    Ok(Guest { db: ctx.studio(&studio_id)?, studio_id, audience, target_id })
}

pub fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get_all(COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
        .find_map(|pair| pair.trim().split_once('=').filter(|(k, _)| *k == name).map(|(_, v)| v))
}

macro_rules! from_guard {
    ($t:ty) => {
        impl<S: Sync> FromRequestParts<S> for $t {
            type Rejection = Fail;
            async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Fail> {
                parts.extensions.get::<$t>().cloned().ok_or_else(|| Fail::internal("access", "handler and route disagree"))
            }
        }
    };
}
from_guard!(Actor);
from_guard!(Guest);

/// A JSON request body.
pub struct Body<T>(pub T);
impl<T: serde::de::DeserializeOwned, S: Send + Sync> FromRequest<S> for Body<T> {
    type Rejection = Fail;
    async fn from_request(req: Request, s: &S) -> Result<Self, Fail> {
        match Json::<T>::from_request(req, s).await {
            Ok(Json(v)) => Ok(Self(v)),
            Err(_) => Err(Fail::new(axum::http::StatusCode::UNPROCESSABLE_ENTITY, "invalid", "Coord couldn't read that request.")),
        }
    }
}
