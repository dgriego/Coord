//! Every route. One file per part of the product, each ending in a `routes` function.
use crate::access::Api;

pub mod auth;
pub mod billing;
pub mod board;
pub mod clip;
pub mod columns;
pub mod components;
pub mod contracts;
pub mod daybook;
#[cfg(not(target_family = "wasm"))]
pub mod fetch;
#[cfg(target_family = "wasm")]
#[path = "fetch_none.rs"]
pub mod fetch;
pub mod files;
pub mod flags;
pub mod install;
pub mod invoices;
pub mod items;
pub mod jump;
pub mod milestones;
pub mod notice;
pub mod notice_clients;
pub mod notice_money;
pub mod notice_orders;
pub mod onboarding;
pub mod ordering;
pub mod outside;
pub mod paper;
pub mod payments;
pub mod portal;
pub mod pos;
pub mod product;
pub mod projects;
pub mod proposals;
pub mod receiving;
pub mod revisions;
pub mod rooms;
pub mod schedules;
pub mod share;
pub mod signed;
pub mod signing;
pub mod tasks;
pub mod time;
pub mod trash;
pub mod types;
pub mod vendors;

/// Files come first: their larger body limit covers only the routes added before it.
pub fn all(api: Api) -> Api {
    let parts = [
        files::routes,
        auth::routes,
        share::routes,
        projects::routes,
        items::routes,
        types::routes,
        clip::routes,
        vendors::routes,
        tasks::routes,
        time::routes,
        trash::routes,
        proposals::routes,
        pos::routes,
        board::routes,
        schedules::routes,
        outside::routes,
        invoices::routes,
        onboarding::routes,
        daybook::routes,
        jump::routes,
        paper::routes,
    ];
    parts.into_iter().fold(api, |api, add| add(api))
}
