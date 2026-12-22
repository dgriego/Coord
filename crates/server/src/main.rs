use coord::{app::App, demo, router};
use std::path::PathBuf;

/// Settings come from the environment: COORD_DATA, COORD_URL, COORD_SECRET, PORT.
#[tokio::main]
async fn main() {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let port = var("PORT").map_or(4000, |p| p.parse().expect("PORT is a number"));
    let url = var("COORD_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
    let secret = var("COORD_SECRET");
    assert!(!url.starts_with("https://") || secret.as_ref().is_some_and(|s| s.len() >= 32), "Set COORD_SECRET to 32 or more random characters");
    let dir = var("COORD_DATA").map_or_else(|| PathBuf::from("data"), PathBuf::from);
    let ctx = App::open(dir, url.clone(), secret).expect("the data folder opens");

    if std::env::args().nth(1).as_deref() == Some("demo") {
        demo::seed(&ctx).await.expect("the demo studio is created");
    }
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("the port is free");
    println!("Coord is at {url}");
    axum::serve(listener, router(ctx)).with_graceful_shutdown(stop()).await.expect("the server runs");
}

async fn stop() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate()).expect("signals work");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
