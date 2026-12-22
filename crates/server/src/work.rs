//! Slow or blocking work, kept off the threads that answer requests. The try-it page runs all of
//! Coord on a browser's one thread, so there the work simply happens.
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub struct Panicked;

#[cfg(not(target_family = "wasm"))]
pub async fn off<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, Panicked> {
    tokio::task::spawn_blocking(f).await.map_err(|_| Panicked)
}
#[cfg(target_family = "wasm")]
pub async fn off<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, Panicked> {
    Ok(f())
}

pub async fn read_file(path: PathBuf) -> io::Result<Vec<u8>> {
    off(move || std::fs::read(path)).await.unwrap_or_else(|_| Err(io::Error::other("panicked")))
}
pub async fn write_file(path: PathBuf, bytes: bytes::Bytes) -> io::Result<()> {
    off(move || std::fs::write(path, bytes)).await.unwrap_or_else(|_| Err(io::Error::other("panicked")))
}
