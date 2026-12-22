//! Every route. One file per part of the product, each ending in a `routes` function.
use crate::access::Api;

mod auth;
mod files;
mod share;

/// Files come first: their larger body limit covers only the routes added before it.
pub fn all(api: Api) -> Api {
    [files::routes, auth::routes, share::routes].into_iter().fold(api, |api, add| add(api))
}
