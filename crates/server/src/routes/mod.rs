//! Every route. One file per part of the product, each ending in a `routes` function.
use crate::access::Api;

pub mod auth;
pub mod board;
pub mod clip;
pub mod components;
pub mod daybook;
pub mod fetch;
pub mod files;
pub mod install;
pub mod invoices;
pub mod items;
pub mod jump;
pub mod onboarding;
pub mod outside;
pub mod paper;
pub mod pos;
pub mod product;
pub mod projects;
pub mod proposals;
pub mod rooms;
pub mod schedules;
pub mod share;
pub mod tasks;
pub mod time;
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
