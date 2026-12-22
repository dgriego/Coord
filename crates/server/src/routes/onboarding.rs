//! Bringing a client on board: contract, then first payment.
use crate::access::Api;
use crate::error::{Fail, Res};
use coord_core::types::*;
use rusqlite::{Connection, Transaction};

pub fn routes(api: Api) -> Api {
    api
}

pub fn load(_c: &Connection, _project: &Id) -> Res<Onboarding> {
    Err(Fail::not_found())
}

/// Call this after a contract is signed or a first payment lands.
pub fn after_signing(_c: &Transaction, _project: &Id) -> Res<()> {
    Ok(())
}
