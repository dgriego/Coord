//! Coord's server: one program, holding the API, the web app and the database.
pub mod access;
pub mod app;
pub mod check;
pub mod db;
pub mod demo;
pub mod error;
pub mod links;
pub mod model;
mod photo;
pub mod routes;
#[cfg(not(target_family = "wasm"))]
mod web;
mod work;

use access::Api;
use app::Ctx;
use axum::Router;
use axum::http::{HeaderName, HeaderValue};
use tower_http::set_header::SetResponseHeaderLayer;

pub fn api(ctx: &Ctx) -> Api {
    routes::all(Api::new(ctx.clone()))
}

pub fn router(ctx: Ctx) -> Router {
    let api = served(api(&ctx).router);
    let secure = ctx.secure();
    let headers = [("x-content-type-options", "nosniff"), ("referrer-policy", "no-referrer"), ("x-robots-tag", "noindex"), ("cache-control", "no-store")];
    // Once a browser has seen the secure address it never tries the plain one.
    let https = secure.then_some(("strict-transport-security", "max-age=31536000"));
    headers.into_iter().chain(https)
        .fold(api, |r, (k, v)| r.layer(SetResponseHeaderLayer::if_not_present(HeaderName::from_static(k), HeaderValue::from_static(v))))
        .with_state(ctx)
}

/// The app's own files, the log and compression. The try-it page has no use for them.
#[cfg(not(target_family = "wasm"))]
fn served(api: Router<Ctx>) -> Router<Ctx> {
    api.fallback(web::serve).layer(axum::middleware::from_fn(log)).layer(tower_http::compression::CompressionLayer::new())
}
#[cfg(target_family = "wasm")]
fn served(api: Router<Ctx>) -> Router<Ctx> {
    api
}

/// Logs the route's pattern, never the real path, so no id or token reaches the log.
#[cfg(not(target_family = "wasm"))]
async fn log(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let method = req.method().clone();
    let route = req.extensions().get::<axum::extract::MatchedPath>().map(|p| p.as_str().to_owned());
    let start = std::time::Instant::now();
    let res = next.run(req).await;
    if let Some(route) = route.filter(|_| cfg!(not(test)) && std::env::var_os("COORD_QUIET").is_none()) {
        println!("{method} {route} {} {:.1}ms", res.status().as_u16(), start.elapsed().as_secs_f64() * 1000.0);
    }
    res
}
