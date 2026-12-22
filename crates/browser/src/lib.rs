//! All of Coord inside a web page: the same server, database and PDFs, answering requests from
//! the page instead of the network. For trying the demo studio from a link. Nothing leaves the page.
use axum::body::Body;
use axum::http::{Request, header::COOKIE};
use axum::Router;
use coord::app::App;
use http_body_util::BodyExt;
use std::cell::OnceCell;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use tower::ServiceExt;

thread_local!(static SERVER: OnceCell<Router> = const { OnceCell::new() });

/// Nothing here waits on a network or another thread, so asking again is always enough.
fn finish<T>(work: impl Future<Output = T>) -> T {
    let (mut work, mut cx) = (pin!(work), Context::from_waker(Waker::noop()));
    loop {
        if let Poll::Ready(out) = work.as_mut().poll(&mut cx) {
            return out;
        }
    }
}

/// Room for the page to write a request into.
#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    Box::leak(vec![0; len].into_boxed_slice()).as_mut_ptr()
}

/// # Safety
/// `at` came from `room(len)` and is used once.
unsafe fn take(at: *mut u8, len: usize) -> Vec<u8> {
    unsafe { Vec::from_raw_parts(at, len, len) }
}

/// Opens the demo studio. The argument is where links should point.
///
/// # Safety
/// `at` came from `room(len)` and is used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn start(at: *mut u8, len: usize) {
    let url = String::from_utf8(unsafe { take(at, len) }).expect("an address");
    let router = finish(async {
        // Only this page can use these links, so the secret isn't one.
        let ctx = App::open("/data".into(), url, Some("the try-it page keeps no secrets".into())).expect("the data folder opens");
        coord::demo::seed(&ctx).await.expect("the demo studio is created");
        coord::router(ctx)
    });
    SERVER.with(|s| s.set(router).expect("started once"));
}

#[derive(serde::Deserialize)]
struct Ask { method: String, path: String, kind: Option<String>, cookie: String }
#[derive(serde::Serialize)]
struct Answer { status: u16, headers: Vec<(String, String)> }

/// One request in, one response out. Both are a length, that much JSON, then the body. The response's
/// first four bytes are its whole length.
///
/// # Safety
/// `at` came from `room(len)` and is used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn answer(at: *mut u8, len: usize) -> *const u8 {
    let bytes = unsafe { take(at, len) };
    let (size, rest) = bytes.split_first_chunk::<4>().expect("a length");
    let (head, body) = rest.split_at(u32::from_le_bytes(*size) as usize);
    let ask: Ask = serde_json::from_slice(head).expect("a request");
    let mut req = Request::builder().method(ask.method.as_str()).uri(ask.path).header("x-coord", "1").header(COOKIE, ask.cookie);
    if let Some(kind) = ask.kind {
        req = req.header("content-type", kind);
    }
    let req = req.body(Body::from(body.to_vec())).expect("a request");
    let router = SERVER.with(|s| s.get().expect("started").clone());
    let (head, body) = finish(async {
        let (parts, body) = router.oneshot(req).await.unwrap_or_else(|never| match never {}).into_parts();
        let headers = parts.headers.iter().map(|(k, v)| (k.to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
        (Answer { status: parts.status.as_u16(), headers }, body.collect().await.map(|b| b.to_bytes()).unwrap_or_default())
    });
    let head = serde_json::to_vec(&head).expect("plain text");
    let size = |n: usize| u32::try_from(n).expect("fits in memory").to_le_bytes();
    let out = [&size(4 + head.len() + body.len())[..], &size(head.len()), &head, &body].concat();
    Box::leak(out.into_boxed_slice()).as_ptr()
}

/// # Safety
/// `at` came from `answer`, whose length was `len`, and is freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn done(at: *mut u8, len: usize) {
    drop(unsafe { take(at, len) });
}
