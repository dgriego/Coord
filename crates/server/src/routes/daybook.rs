//! The Daybook: what needs someone today, found by Coord and said plainly.
use crate::access::Api;
use crate::error::Res;
use crate::model::View;
use coord_core::types::*;
use rusqlite::Connection;
use std::collections::HashMap;

pub fn routes(api: Api) -> Api {
    api
}

/// The cards for one project's hub, most urgent first.
pub fn for_project(_c: &Connection, _project: &Id, _view: View) -> Res<Vec<Card>> {
    Ok(vec![])
}

/// How many things wait on the studio, by project.
pub fn counts(_c: &Connection) -> Res<HashMap<Id, u32>> {
    Ok(HashMap::new())
}
