//! What someone would try who means harm, or who makes an unlucky mistake.
use crate::fixture::{Part, Studio, part};
use crate::world::{As, PNG, Reply, World};
use axum::body::Body;
use axum::http::{Method, Request};
use coord::access::Who;
use coord::app::App;
use coord::db::new_id;
use coord_core::types::*;
use image::metadata::Orientation;
use image::{ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage};
use serde_json::{Value, json};
use std::io::Cursor;
use tower::ServiceExt;

/// Stands in for a home's coordinates.
const PLACE: &[u8] = b"45.5152N 122.6784W";

fn has_place(b: &[u8]) -> bool {
    b.windows(PLACE.len()).any(|w| w == PLACE)
}

fn drawn(format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(vec![]);
    RgbImage::from_fn(64, 40, |x, y| Rgb([90, u8::try_from(x * 3).unwrap(), u8::try_from(y * 5).unwrap()])).write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// As a phone writes it: held sideways, with the place in every spot a place can hide.
fn phone_jpeg() -> Vec<u8> {
    let part = |marker: u8, head: &[u8]| {
        let size = u16::try_from(2 + head.len() + PLACE.len()).unwrap().to_be_bytes();
        [&[0xFF, marker], &size[..], head, PLACE].concat()
    };
    let exif = part(0xE1, b"Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0");
    let plain = drawn(ImageFormat::Jpeg);
    [&plain[..2], &exif, &part(0xE1, b"http://ns.adobe.com/xap/1.0/\0"), &part(0xE2, b"MPF\0"), &part(0xFE, b""), &plain[2..], &plain, PLACE].concat()
}

fn phone_png() -> Vec<u8> {
    let plain = drawn(ImageFormat::Png);
    let chunk = |kind: &[u8]| [&u32::try_from(PLACE.len()).unwrap().to_be_bytes(), kind, PLACE, &[0; 4]].concat();
    [&plain[..33], &chunk(b"eXIf"), &chunk(b"tEXt"), &chunk(b"iTXt"), &plain[33..], PLACE].concat()
}

fn phone_webp() -> Vec<u8> {
    let plain = drawn(ImageFormat::WebP);
    let chunk = |kind: &[u8]| [kind, &u32::try_from(PLACE.len()).unwrap().to_le_bytes(), PLACE].concat();
    let mut out = [&plain[..12], b"VP8X\x0A\0\0\0\x0C\0\0\0\x3F\0\0\x27\0\0", &plain[12..], &chunk(b"EXIF"), &chunk(b"XMP ")].concat();
    let size = u32::try_from(out.len() - 8).unwrap().to_le_bytes();
    out[4..8].copy_from_slice(&size);
    out
}

/// A photo of a client's living room must not carry the client's address to the vendor.
#[tokio::test]
async fn photos_lose_where_they_were_taken() {
    let s = Studio::new().await;
    for (name, photo) in [("jpeg", phone_jpeg()), ("png", phone_png()), ("webp", phone_webp())] {
        assert!(has_place(&photo));
        let file: FileInfo = s.owner.upload(name, photo.leak(), false).await.ok();
        let rug = s.item(name, 100, 0, &[]);
        s.owner.patch(&format!("/api/items/{rug}"), json!({"image": file.id})).await.is(200);
        s.proposed(&[&rug]).await;
        let got = s.client().await.get(&format!("/files/{}", file.id)).await.is(200).bytes;
        assert!(!has_place(&got), "{name}");
        assert_eq!(got.len(), usize::try_from(file.size).unwrap());
        let mut read = ImageReader::new(Cursor::new(&got)).with_guessed_format().unwrap().into_decoder().unwrap();
        assert_eq!(read.orientation().unwrap(), if name == "jpeg" { Orientation::Rotate90 } else { Orientation::NoTransforms }, "{name} stays the right way up");
        assert_eq!(image::load_from_memory(&got).unwrap().to_rgb8(), image::load_from_memory(&drawn(ImageFormat::from_extension(name).unwrap())).unwrap().to_rgb8(), "{name} looks the same");
    }
}

/// The most memory this program has used so far, in megabytes.
fn most_memory() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    status.lines().find_map(|l| l.strip_prefix("VmHWM:")).unwrap().trim().trim_end_matches(" kB").parse::<u64>().unwrap() / 1024
}

/// Each password check takes 19 MB on purpose. 150 strangers at once must not take 3 GB.
#[tokio::test]
async fn a_crowd_at_the_door_does_not_fill_the_memory() {
    let w = World::new();
    let before = most_memory();
    let mut crowd = tokio::task::JoinSet::new();
    for i in 0..150 {
        let who = w.nobody();
        crowd.spawn(async move { who.post("/api/login", json!({"email": format!("p{i}@example.com"), "password": "guess guess"})).await.status.as_u16() });
    }
    assert!(crowd.join_all().await.iter().all(|s| *s == 422));
    let used = most_memory() - before;
    assert!(used < 1000, "{used} MB");
}

/// Ten wrong guesses close the door for 15 minutes. Guessing on doesn't keep it closed for longer.
#[tokio::test]
async fn a_stranger_cannot_keep_the_owner_out() {
    let w = World::new();
    w.owner("sam@example.com").await;
    let nobody = w.nobody();
    let try_with = async |password: &str| nobody.post("/api/login", json!({"email": "sam@example.com", "password": password})).await;
    for _ in 0..2 {
        for _ in 0..9 {
            try_with("guess guess").await.is(422);
        }
        try_with("a long password").await.is(204);
    }
    for _ in 0..10 {
        try_with("guess guess").await.is(422);
    }
    for _ in 0..5 {
        try_with("guess guess").await.is(429);
    }
    let tries: u32 = w.ctx.control.read(|c| Ok(c.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?)).await.unwrap();
    assert_eq!(tries, 10);
}

#[tokio::test]
async fn private_answers_are_not_kept_by_the_browser() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = App::open(dir.path().to_owned(), "https://coord.test".into(), Some("test secret".into())).unwrap();
    let headers = async |path: &str| coord::router(ctx.clone()).oneshot(Request::get(path).body(Body::empty()).unwrap()).await.unwrap().headers().clone();
    let got = headers("/api/me").await;
    assert_eq!((&got["cache-control"], &got["x-content-type-options"], &got["referrer-policy"]), (&"no-store".parse().unwrap(), &"nosniff".parse().unwrap(), &"no-referrer".parse().unwrap()));
    assert!(got["strict-transport-security"].to_str().unwrap().starts_with("max-age="));
    assert!(!got.contains_key("access-control-allow-origin"));
}

#[tokio::test]
async fn the_data_folder_is_closed_to_others() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    App::open(dir.path().to_owned(), "http://coord.test".into(), None).unwrap();
    assert_eq!(std::fs::metadata(dir.path()).unwrap().permissions().mode() & 0o777, 0o700);
}

/// Every amount stays within a billion dollars. A larger one is refused, not wrapped around.
#[tokio::test]
async fn impossible_amounts_and_dates_are_refused() {
    let s = Studio::new().await;
    let most = 100_000_000_000_i64;
    let part = json!({"name": "Marble", "qty": 1_000_000_000, "unit": "ea", "unit_cost": most, "com": false, "ship_to": ""});
    let item = |parts: usize, markup: i64| json!({"room_id": s.room, "name": "Palace", "pricing": {"mode": "markup", "markup": markup}, "components": vec![&part; parts]});
    let at = format!("/api/projects/{}/items", s.project);
    s.owner.post(&at, item(50, 10_000_000)).await.is(422);
    s.owner.post(&at, item(1, 0)).await.is(422);
    assert_eq!(s.count("SELECT COUNT(*) FROM items"), 0, "nothing was kept");
    s.owner.get(&format!("/api/projects/{}", s.project)).await.is(200);

    for (field, bad) in [("freight", json!(-1)), ("freight", json!(most + 1)), ("freight", json!(0.5)), ("qty", json!(0)), ("qty", json!(-1)), ("freight", json!("12"))] {
        s.owner.post(&at, json!({"room_id": s.room, "name": "Rug", "components": [], field: bad})).await.is(422);
    }
    for bad in ["0206-01-14", "9999-12-31", "-009999-01-01", "2026-02-30", "soon"] {
        s.owner.patch(&format!("/api/projects/{}", s.project), json!({"install_date": bad})).await.is(422);
    }
    let rug = s.item("Rug", 10_000, 0, &[]);
    let p = s.proposed(&[&rug]).await;
    s.client().await.agree().await;
    for bad in [json!(0), json!(-500), json!(1.5), json!(most + 1), json!(i64::MAX), json!("100")] {
        s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": "", "amount": bad})).await.is(422);
    }
    assert_eq!(s.count("SELECT COUNT(*) FROM payments"), 0);
}

/// Two clicks, two phones, two people: each of these happens once.
#[tokio::test]
async fn doing_it_twice_at_once_happens_once() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 10_000, 0, &[part("Rug", &s.vendor("Loom"), 1000, 5_000)]);
    let p = s.proposed(&[&rug]).await;
    let client = s.client().await;
    client.say(&p.lines[0].id, "approved", "").await;
    let path = format!("/proposals/{}/sign", p.id);
    let sign = || client.post(&path, json!({"name": "Dana"}));
    let both = |a: Reply, b: Reply| {
        let mut out = [a.status.as_u16(), b.status.as_u16()];
        out.sort_unstable();
        out
    };
    let (a, b) = tokio::join!(sign(), sign());
    assert_eq!(both(a, b), [200, 409]);

    let path = format!("/api/proposals/{}/payments", p.id);
    let (a, b) = tokio::join!(s.owner.post(&path, json!({"note": ""})), s.owner.post(&path, json!({"note": ""})));
    assert_eq!(both(a, b), [200, 409]);
    assert_eq!((s.count("SELECT SUM(amount) FROM payments"), s.count("SELECT COUNT(*) FROM payments")), (10_825, 1));

    // A typed amount too. A real second payment of the same size gets a note.
    let extra = |note: &str| json!({"note": note, "amount": 500});
    let (a, b) = tokio::join!(s.owner.post(&path, extra("Check 7")), s.owner.post(&path, extra("Check 7")));
    assert_eq!(both(a, b), [200, 409]);
    s.owner.post(&path, extra("Check 8")).await.is(200);
    assert_eq!(s.count("SELECT SUM(amount) FROM payments"), 11_825);

    let path = format!("/api/links/trade/{}", s.project);
    let (a, b) = tokio::join!(s.owner.post(&path, json!({})), s.owner.post(&path, json!({})));
    assert_eq!(a.ok::<ShareLink>().url, b.ok::<ShareLink>().url);
}

#[tokio::test]
async fn a_vendor_link_cannot_fill_the_disk_or_pass_off_a_price_list() {
    let s = Studio::new().await;
    let mill = s.vendor("Mill");
    s.clear(&[&s.item("Sofa", 1, 0, &[Part { com: true, ..part("Linen", &mill, 1000, 1) }])]);
    let po = s.ordered().await.remove(0);
    let vendor = s.outside("vendor", &po.po.id).await;
    let cutting = format!("/po/cutting/{}?name=c", s.component("Linen"));
    vendor.upload(&cutting, b"%PDF-1.7 our prices").await.is(422);
    vendor.upload(&cutting, PNG).await.is(200);
    for _ in 0..99 {
        vendor.upload("/po/file?name=ack.png", PNG).await.is(200);
    }
    vendor.upload("/po/file?name=ack.png", PNG).await.is(429);
    vendor.upload(&cutting, PNG).await.is(429);
    assert_eq!(s.count("SELECT COUNT(*) FROM files"), 100);
}

/// Another studio's owner, asking every address with real ids from this one.
#[tokio::test]
async fn real_ids_from_another_studio_open_nothing() {
    let s = Studio::new().await;
    let loom = s.vendor("Loom");
    let rug = s.item("Rug", 10_000, 0, &[part("Rug", &loom, 1000, 5_000)]);
    let p = s.proposed(&[&rug]).await;
    s.client().await.agree().await;
    s.owner.post(&format!("/api/proposals/{}/payments", p.id), json!({"note": ""})).await.is(200);
    let po = s.ordered().await.remove(0).po.id;
    let photo = s.photo().await;
    s.owner.post(&format!("/api/projects/{}/notes", s.project), json!({"text": "The gate code"})).await.is(204);
    s.owner.post("/api/tasks", json!({"name": "Call Dana", "project_id": s.project})).await.is(200);
    let schedule: Schedule = s.owner.post(&format!("/api/projects/{}/schedules", s.project), json!({"name": "Rugs", "prefix": "R"})).await.ok();
    let person = s.owner.get("/api/me").await.ok::<Me>().person.id;
    let real = |kind: &str| match kind {
        "projects" | "client" => s.project.clone(),
        "rooms" => s.room.clone(),
        "items" => rug.clone(),
        "pos" | "vendor" => po.clone(),
        "vendors" => loom.clone(),
        "files" => photo.clone(),
        "proposals" => p.id.clone(),
        "schedules" => schedule.id.clone(),
        "people" => person.clone(),
        "components" | "memo" => s.component("Rug"),
        "notes" | "tasks" | "payments" => s.text(&format!("SELECT id FROM {kind} LIMIT 1")),
        _ => "nothing".into(),
    };
    let other = s.w.owner("other@example.com").await;
    let touched = s.count("SELECT total_changes()");
    let mut asked = 0;
    for r in coord::api(&s.w.ctx).routes.into_iter().filter(|r| r.path.contains('{') && matches!(r.who, Who::Member | Who::Costs | Who::Owner)) {
        let mut path: Vec<String> = vec![];
        for part in r.path.split('/') {
            let part = match part {
                "{audience}" => "client".into(),
                p if p.starts_with('{') => real(path.last().unwrap()),
                p => p.into(),
            };
            path.push(part);
        }
        let got = other.send(r.method.clone(), &path.join("/"), (r.method != Method::GET).then(|| everything(&s, &rug))).await;
        // Deleting what isn't there is fine, and so is a list that's empty.
        assert!(matches!(got.status.as_u16(), 204 | 404 | 409 | 422) || got.json().is_array(), "{} {} gave {}", r.method, r.path, got.status);
        let text = String::from_utf8_lossy(&got.bytes);
        assert!(!["Hollis", "Loom", "gate code"].iter().any(|private| text.contains(private)), "{} {} said {text}", r.method, r.path);
        asked += 1;
    }
    assert!(asked > 60);
    assert_eq!(s.count("SELECT total_changes()"), touched, "nothing here changed");
}

/// One body that every request accepts, so the answer is about the id and not the body.
fn everything(s: &Studio, item: &Id) -> Value {
    json!({
        "name": "X", "room_id": s.room, "components": [], "item_ids": [item], "component_ids": [], "note": "", "text": "x", "task": "x", "day": "2026-12-22", "time": 60, "billable": true,
        "is_final": false, "amount": 100, "prefix": "X", "reasons": [], "carrier": "UPS", "number": "1", "column_id": "x", "approve": true, "file_id": "x", "template_id": "x", "values": {}, "fields": [],
    })
}

/// Inside one studio, a thing from one project can't be slipped into another.
#[tokio::test]
async fn ids_from_another_project_are_refused_inside_a_request() {
    let s = Studio::new().await;
    let loom = s.vendor("Loom");
    let (project, room) = (new_id(), new_id());
    s.add_project(&project, &room, "Pine Cottage", "PINE", "The Reyes family");
    let mine = s.item("Rug", 10_000, 0, &[part("Rug", &loom, 1000, 5_000)]);
    let theirs = s.item_in(&project, &room, "Lamp", 10_000, 0, &[part("Lamp", &loom, 1000, 5_000)]);
    s.clear(&[&mine, &theirs]);
    let lamp = s.component("Lamp");
    let photo = s.photo().await;
    let private: FileInfo = s.owner.upload("ack.png", PNG, true).await.ok();
    let schedule: Schedule = s.owner.post(&format!("/api/projects/{}/schedules", s.project), json!({"name": "Rugs", "prefix": "R"})).await.ok();
    let draft: Proposal = s.owner.post(&format!("/api/projects/{}/proposals", s.project), json!({"item_ids": [mine]})).await.ok();
    let part = |id: &str, vendor: &str| json!({"id": id, "name": "Lamp", "qty": 1000, "unit": "ea", "com": false, "ship_to": "", "vendor_id": vendor});
    let (at, item) = (format!("/api/projects/{}", s.project), format!("/api/items/{mine}"));
    let tries = [
        (Method::POST, format!("{at}/items"), json!({"room_id": room, "name": "Sneaky", "components": []})),
        (Method::PATCH, item.clone(), json!({"room_id": room})),
        (Method::PATCH, item.clone(), json!({"components": [part(&lamp, "")]})),
        (Method::PATCH, item.clone(), json!({"components": [part("", "nobody")]})),
        (Method::PATCH, item.clone(), json!({"image": "nothing"})),
        (Method::PATCH, item.clone(), json!({"image": private.id})),
        (Method::PATCH, item.clone(), json!({"type_id": "nothing"})),
        (Method::PUT, format!("{item}/memo/{lamp}"), json!({"file_id": photo})),
        (Method::POST, format!("{at}/proposals"), json!({"item_ids": [theirs]})),
        (Method::PATCH, format!("/api/proposals/{}", draft.id), json!({"item_ids": [mine, theirs]})),
        (Method::POST, format!("{at}/pos"), json!({"component_ids": [lamp]})),
        (Method::POST, format!("/api/schedules/{}/rows", schedule.id), json!({"item_id": theirs})),
        (Method::POST, "/api/tasks".into(), json!({"name": "x", "project_id": s.project, "link_kind": "item", "link_id": theirs})),
        (Method::POST, "/api/tasks".into(), json!({"name": "x", "assignee": "nobody"})),
        (Method::PATCH, at.clone(), json!({"lead": "nobody"})),
        (Method::PATCH, at.clone(), json!({"team": ["nobody"]})),
        (Method::POST, format!("{at}/time"), json!({"task": "x", "day": "2026-12-22", "time": 60, "billable": true, "person": "nobody"})),
    ];
    let touched = s.text("SELECT group_concat(item_id || name || COALESCE(vendor_id, '')) FROM components");
    for (method, path, body) in tries {
        let got = s.owner.send(method.clone(), &path, Some(body.clone())).await.status.as_u16();
        assert!(matches!(got, 404 | 409 | 422), "{method} {path} {body} gave {got}");
    }
    assert_eq!(s.text("SELECT group_concat(item_id || name || COALESCE(vendor_id, '')) FROM components"), touched);
}

/// Someone who can't see costs sends them anyway, in every way that takes one, and tries to work one out.
#[tokio::test]
async fn costs_cannot_be_set_or_worked_out_without_permission() {
    let s = Studio::new().await;
    let lee: As = s.w.teammate(&s.owner, "lee@example.com", false).await;
    let sofa = s.item("Sofa", 0, 0, &[part("Frame", &s.vendor("Shop"), 1000, 777_123)]);
    s.run("UPDATE items SET fixed_price = NULL, markup = 350000");
    let price = s.owner.get(&format!("/api/items/{sofa}")).await.ok::<Item>().price;
    let frame = json!({"id": s.component("Frame"), "name": "Frame", "vendor_id": s.text("SELECT id FROM vendors"), "qty": 1000, "unit": "ea", "unit_cost": 1, "com": false, "ship_to": ""});
    // With no markup the price would be the cost.
    for body in [json!({"pricing": {"mode": "markup", "markup": 0}}), json!({"pricing": {"mode": "fixed", "price": 1}}), json!({"components": [frame]})] {
        let got = lee.patch(&format!("/api/items/{sofa}"), body).await.ok::<Item>();
        assert!(got.costs.is_none() && got.components[0].unit_cost.is_none());
        assert_eq!(got.price, price);
    }
    // A cost of their own would come back with the studio's markup on it.
    let new = json!({"room_id": s.room, "name": "Test", "components": [{"name": "x", "qty": 1000, "unit": "ea", "unit_cost": 10_000, "com": false, "ship_to": ""}]});
    assert_eq!(lee.post(&format!("/api/projects/{}/items", s.project), new).await.ok::<Item>().price, Cents(0));
    assert_eq!(s.count("SELECT unit_cost FROM components WHERE name = 'Frame'"), 777_123);
}

/// The program itself: the sample studio's password is public, and a laptop's server is for that laptop.
#[tokio::test]
async fn the_program_stays_on_this_computer_until_it_has_an_address() {
    let dir = tempfile::tempdir().unwrap();
    let run = || {
        let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_coord"));
        c.env("COORD_DATA", dir.path()).env("COORD_SECRET", "x".repeat(40)).env_remove("COORD_URL").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        c
    };
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut public = run().arg("demo").env("COORD_URL", "https://coord.test").env("PORT", port.to_string()).spawn().unwrap();
    let mut refused = None;
    for _ in 0..100 {
        refused = public.try_wait().unwrap();
        if refused.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let _ = public.kill();
    assert!(refused.is_some_and(|r| !r.success()), "the demo doesn't start on a public address");

    let mut home = run().env("PORT", port.to_string()).spawn().unwrap();
    let mine = format!(":{port:04X} 00000000:0000 0A");
    let mut listening = None;
    for _ in 0..100 {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        let table = std::fs::read_to_string("/proc/net/tcp").unwrap();
        listening = table.lines().find(|l| l.contains(&mine)).map(|l| l.split_whitespace().nth(1).unwrap().to_owned());
        if listening.is_some() {
            break;
        }
    }
    let _ = home.kill().and_then(|()| home.wait());
    assert_eq!(listening.unwrap(), format!("0100007F:{port:04X}"));
}
