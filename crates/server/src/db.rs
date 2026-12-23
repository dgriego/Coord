//! Storage. One small control file says who can sign in; every studio's own data lives in its own
//! file, so a query can't reach another studio even by mistake, and deleting a studio is deleting a file.
use crate::error::{Fail, Res};
use coord_core::types::{At, Day, Id};
use rand::Rng;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

/// Append a step to change the schema. Never edit one that has shipped.
const CONTROL: &[&str] = &[include_str!("sql/control.sql")];
const STUDIO: &[&str] = &[include_str!("sql/studio.sql"), include_str!("sql/studio-2-house.sql"), include_str!("sql/studio-3-schedules.sql")];

#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

impl Db {
    pub fn control(path: &Path) -> Res<Self> {
        Self::open(path, CONTROL)
    }
    pub fn studio(path: &Path) -> Res<Self> {
        Self::open(path, STUDIO)
    }

    fn open(path: &Path, steps: &[&str]) -> Res<Self> {
        let mut c = Connection::open(path)?;
        c.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000; PRAGMA secure_delete = ON; PRAGMA cache_size = -16000;",
        )?;
        c.set_prepared_statement_cache_capacity(256);
        rusqlite::vtab::array::load_module(&c)?;
        let done: usize = c.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, step) in steps.iter().enumerate().skip(done) {
            let tx = c.transaction()?;
            tx.execute_batch(step)?;
            tx.pragma_update(None, "user_version", i + 1)?;
            tx.commit()?;
        }
        Ok(Self(Arc::new(Mutex::new(c))))
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        // A panic mid-transaction rolls it back, so the connection is still good.
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Runs queries off the async threads. They take microseconds, so one connection is plenty.
    pub async fn read<T: Send + 'static>(&self, f: impl FnOnce(&Connection) -> Res<T> + Send + 'static) -> Res<T> {
        let db = self.clone();
        join(crate::work::off(move || f(&db.lock())).await)
    }

    /// All or nothing: an `Err` undoes everything.
    pub async fn write<T: Send + 'static>(&self, f: impl FnOnce(&Transaction) -> Res<T> + Send + 'static) -> Res<T> {
        let db = self.clone();
        join(crate::work::off(move || db.write_now(f)).await)
    }

    /// `write` for code that isn't async, such as the demo seed.
    pub fn write_now<T>(&self, f: impl FnOnce(&Transaction) -> Res<T>) -> Res<T> {
        let mut c = self.lock();
        let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let out = f(&tx)?;
        tx.commit()?;
        Ok(out)
    }
}

fn join<T>(r: Result<Res<T>, crate::work::Panicked>) -> Res<T> {
    r.unwrap_or_else(|_| Err(Fail::internal("task", "panicked")))
}

/// Opaque: says nothing about what or who it is.
pub fn new_id() -> Id {
    random_text(12)
}

pub fn random_text(len: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut rng = rand::rng();
    (0..len).map(|_| char::from(ALPHABET[rng.random_range(0..ALPHABET.len())])).collect()
}

pub fn now() -> At {
    At(jiff::Timestamp::now().as_second())
}

/// Today where the studio is.
pub fn today(c: &Connection) -> Res<Day> {
    Ok(jiff::Timestamp::now().to_zoned_datetime(zone(c)?).date().to_string())
}

pub fn zone(c: &Connection) -> Res<jiff::tz::TimeZone> {
    let tz: String = c.prepare_cached("SELECT tz FROM studio")?.query_row([], |r| r.get(0))?;
    Ok(jiff::tz::TimeZone::get(&tz).unwrap_or(jiff::tz::TimeZone::UTC))
}

/// Ids for `WHERE id IN rarray(?)`.
pub fn list(ids: &[Id]) -> std::rc::Rc<Vec<rusqlite::types::Value>> {
    std::rc::Rc::new(ids.iter().cloned().map(Into::into).collect())
}
