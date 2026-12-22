//! What every request can reach: storage, the signing secret and settings.
use crate::db::{Db, random_text};
use crate::error::{Fail, Res};
use coord_core::types::Id;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

pub type Ctx = Arc<App>;

pub struct App {
    pub control: Db,
    studios: Mutex<HashMap<Id, Db>>,
    dir: PathBuf,
    secret: String,
    /// Where people reach Coord. Used in links to copy.
    pub public_url: String,
    /// Checking a password takes 19 MB on purpose, and a PDF can take more. Without a queue, a few
    /// hundred strangers signing in at once would use up the machine.
    pub passwords: Semaphore,
    pub printing: Semaphore,
}

impl App {
    pub fn open(dir: PathBuf, public_url: String, secret: Option<String>) -> Res<Ctx> {
        std::fs::create_dir_all(dir.join("studios")).and_then(|()| only_ours(&dir)).map_err(|e| Fail::internal("data folder", e.kind()))?;
        let secret = match secret {
            Some(s) => s,
            None => local_secret(&dir)?,
        };
        let control = Db::control(&dir.join("control.db"))?;
        Ok(Arc::new(Self {
            control, studios: Mutex::default(), dir, secret, public_url: public_url.trim_end_matches('/').to_owned(), passwords: Semaphore::new(4), printing: Semaphore::new(2),
        }))
    }

    pub fn secure(&self) -> bool {
        self.public_url.starts_with("https://")
    }

    /// `id` always comes from the control file, never from a request.
    pub fn studio(&self, id: &Id) -> Res<Db> {
        let mut open = self.studios.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(db) = open.get(id) {
            return Ok(db.clone());
        }
        let home = self.studio_dir(id);
        std::fs::create_dir_all(home.join("files")).map_err(|e| Fail::internal("studio folder", e.kind()))?;
        let db = Db::studio(&home.join("studio.db"))?;
        open.insert(id.clone(), db.clone());
        Ok(db)
    }

    /// Everything the studio ever stored, gone.
    pub fn delete_studio(&self, id: &Id) -> Res<()> {
        self.studios.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(id);
        std::fs::remove_dir_all(self.studio_dir(id)).map_err(|e| Fail::internal("studio folder", e.kind()))
    }

    fn studio_dir(&self, id: &Id) -> PathBuf {
        self.dir.join("studios").join(id)
    }
    pub fn file_path(&self, studio: &Id, file: &Id) -> PathBuf {
        self.studio_dir(studio).join("files").join(file)
    }

    /// A share link's token comes from its id and the secret, so it can be copied again
    /// although only its hash is stored.
    pub fn link_token(&self, link_id: &Id) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes()).expect("any key length works");
        mac.update(b"link:");
        mac.update(link_id.as_bytes());
        hex(&mac.finalize().into_bytes())
    }
}

/// Nobody else with an account on this machine can look inside.
#[cfg(unix)]
fn only_ours(dir: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn only_ours(_: &std::path::Path) -> std::io::Result<()> {
    Ok(())
}

/// On a laptop the secret is a file only its owner can read. In production set COORD_SECRET.
fn local_secret(dir: &std::path::Path) -> Res<String> {
    use std::io::Write;
    let path = dir.join("secret");
    if let Ok(s) = std::fs::read_to_string(&path) {
        return Ok(s);
    }
    let s = random_text(48);
    let mut fresh = std::fs::OpenOptions::new();
    fresh.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut fresh, 0o600);
    fresh.open(&path)
        .and_then(|mut f| f.write_all(s.as_bytes()))
        .map_err(|e| Fail::internal("secret file", e.kind()))?;
    Ok(s)
}

/// Tokens are stored only like this.
pub fn hash_token(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
