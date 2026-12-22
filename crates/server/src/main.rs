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
    let demo = std::env::args().nth(1).as_deref() == Some("demo");
    assert!(!demo || !url.starts_with("https://"), "The demo studio's password is public, so it only runs on your own computer");
    let ctx = App::open(dir, url.clone(), secret).expect("the data folder opens");

    if demo {
        demo::seed(&ctx).await.expect("the demo studio is created");
    }
    // Without a public address there is nobody to reach but this computer.
    let here = ["http://localhost", "http://127.0.0.1"].iter().any(|own| url.starts_with(own));
    let listener = tokio::net::TcpListener::bind((if here { "127.0.0.1" } else { "0.0.0.0" }, port)).await.expect("the port is free");
    // A panic's own words can quote what it was working on, such as a client's name.
    std::panic::set_hook(Box::new(|p| eprintln!("panic at {}", p.location().map(ToString::to_string).unwrap_or_default())));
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
