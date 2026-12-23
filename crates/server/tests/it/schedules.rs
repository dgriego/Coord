use crate::fixture::{Studio, part};
use coord_core::types::*;
use serde_json::{Value, json};

impl Studio {
    async fn row(&self, schedule: &Id, body: Value) -> Schedule {
        self.owner.post(&format!("/api/schedules/{schedule}/rows"), body).await.ok()
    }
    async fn lighting(&self) -> Schedule {
        self.owner.post(&format!("/api/projects/{}/schedules", self.project), json!({"name": "Lighting", "prefix": "L"})).await.ok()
    }
}

#[tokio::test]
async fn rows_fill_from_their_item_and_keep_the_tags_people_give_them() {
    let s = Studio::new().await;
    let sconce = s.item("Sconce", 10_000, 0, &[part("Sconce", &s.vendor("Lumen"), 1000, 5_000)]);
    s.run("UPDATE items SET qty = 2, notes = 'Client hates chrome', specs = '{\"Finish\":\"Brass\",\"Bulb\":\"E12\",\"From\":\"Lumen Co\"}'");
    let schedule = s.lighting().await;
    let one = s.row(&schedule.id, json!({"item_id": sconce})).await;
    let r = &one.rows[0];
    assert_eq!((r.tag.as_str(), r.name.as_str(), r.location.as_str(), r.qty, r.finish.as_str(), r.spec.as_str(), r.notes.as_str()), ("L-1", "Sconce", "Living room", 2, "Brass", "", ""));
    assert_eq!(r.details.get("bulb").map(String::as_str), Some("E12"));
    s.row(&schedule.id, json!({"name": "Recessed can", "tag": "L-7", "qty": 10, "location": "Kitchen"})).await;
    let three = s.row(&schedule.id, json!({"name": "Pendant", "finish": "Black"})).await;
    assert_eq!(three.rows.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["L-1", "L-7", "L-8"]);
    s.owner.post(&format!("/api/schedules/{}/rows", schedule.id), json!({"qty": 1})).await.is(422);
    s.owner.patch(&format!("/api/schedule-rows/{}", r.id), json!({"tag": " "})).await.is(422);
    s.owner.patch(&format!("/api/schedule-rows/{}", r.id), json!({"qty": 0})).await.is(422);
    let edited: Schedule = s.owner.patch(&format!("/api/schedule-rows/{}", r.id), json!({"tag": "A1", "finish": ""})).await.ok();
    assert_eq!((edited.rows[0].tag.as_str(), edited.rows[0].finish.as_str()), ("A1", ""));
}

/// docs/acceptance.md, story 7: the electrician never sees half-made changes.
#[tokio::test]
async fn the_contractor_sees_what_was_issued_and_why_it_changed() {
    let s = Studio::new().await;
    let schedule = s.lighting().await;
    let issue = format!("/api/schedules/{}/issue", schedule.id);
    s.owner.post(&issue, json!({"note": "", "reasons": []})).await.is(409);
    s.row(&schedule.id, json!({"name": "Sconce", "finish": "Nickel"})).await;
    let two = s.row(&schedule.id, json!({"name": "Can", "qty": 10})).await;
    let trade = s.outside("trade", &s.project).await;
    let page = async || trade.get("/schedules").await.ok::<TradeHome>();
    assert_eq!(page().await.schedules.len(), 0, "nothing is issued yet");
    let first: Schedule = s.owner.post(&issue, json!({"note": "For rough-in", "reasons": []})).await.ok();
    assert_eq!((first.revisions[0].number, first.changes.len()), (1, 0));
    s.owner.post(&issue, json!({"note": "", "reasons": []})).await.is(409);

    let (sconce, can) = (&two.rows[0].id, &two.rows[1].id);
    s.owner.patch(&format!("/api/schedule-rows/{sconce}"), json!({"finish": "Brass"})).await.is(200);
    s.owner.patch(&format!("/api/schedule-rows/{can}"), json!({"qty": 12})).await.is(200);
    let live = s.row(&schedule.id, json!({"name": "Pendant", "tag": "L-7"})).await;
    let what: Vec<_> = live.changes.iter().map(|c| (c.tag.as_str(), c.what.as_str())).collect();
    assert_eq!(what, [("L-1", "Finish Nickel → Brass"), ("L-2", "Quantity 10 → 12"), ("L-7", "Added")]);
    assert_eq!(page().await.schedules[0].rows[1].qty, 10, "the contractor still has the issued one");

    let pendant = &live.rows[2].id;
    let why = |id: &Id, reason: &str, day: &str| json!({"row_id": id, "reason": reason, "day": day});
    let ok = [why(sconce, "Client chose brass", "2026-11-02"), why(can, "Longer run", "2026-11-02")];
    s.owner.post(&issue, json!({"note": "", "reasons": ok})).await.is(422);
    s.owner.post(&issue, json!({"note": "", "reasons": [ok[0], ok[1], why(pendant, "", "2026-11-02")]})).await.is(422);
    s.owner.post(&issue, json!({"note": "", "reasons": [ok[0], ok[1], why(pendant, "New", "")]})).await.is(422);
    let second: Schedule = s.owner.post(&issue, json!({"note": "Brass", "reasons": [ok[0], ok[1], why(pendant, "New", "2026-11-03")]})).await.ok();
    assert_eq!((second.revisions[0].number, second.changes.len()), (2, 0));
    let seen = page().await.schedules.remove(0);
    assert_eq!((seen.revision.number, seen.rows.len(), seen.revision.changes[1].reason.as_str(), seen.revision.changes[1].day.as_deref()), (2, 3, "Longer run", Some("2026-11-02")));

    let gone: Schedule = s.owner.delete(&format!("/api/schedule-rows/{can}")).await.ok();
    assert_eq!((gone.changes[0].tag.as_str(), gone.changes[0].what.as_str()), ("L-2", "Removed"));
    let next = s.row(&schedule.id, json!({"name": "Strip"})).await;
    assert_eq!(next.rows.last().unwrap().tag, "L-8", "a tag the contractor knows isn't given to something else");
}

#[tokio::test]
async fn schedules_can_be_renamed_and_removed() {
    let s = Studio::new().await;
    let schedule = s.lighting().await;
    let path = format!("/api/schedules/{}", schedule.id);
    let named: Schedule = s.owner.patch(&path, json!({"name": "Electrical", "prefix": "E"})).await.ok();
    assert_eq!(named.name, "Electrical");
    let (project, room) = (coord::db::new_id(), coord::db::new_id());
    s.add_project(&project, &room, "Other", "OTH", "Someone else");
    let theirs = s.item_in(&project, &room, "Lamp", 1, 0, &[]);
    s.owner.post(&format!("{path}/rows"), json!({"item_id": theirs})).await.is(422);
    s.owner.delete(&path).await.is(204);
    s.owner.delete(&path).await.is(404);
    assert_eq!(s.owner.get(&format!("/api/projects/{}/schedules", s.project)).await.ok::<Vec<Schedule>>().len(), 0);
}

/// Daniel, December 2026: a lighting schedule only takes lighting, and the same for every other kind.
#[tokio::test]
async fn a_schedule_only_takes_its_own_kind() {
    let s = Studio::new().await;
    let vendor = s.vendor("Lumen");
    let (sofa, sconce, odd) = (s.item("Leather sofa", 1, 0, &[part("Sofa", &vendor, 1000, 1)]), s.item("Vanity sconce", 1, 0, &[]), s.item("The Marlowe", 1, 0, &[]));
    let schedule = s.lighting().await;
    assert_eq!(schedule.kind, ScheduleKind::Lighting);
    let rows = format!("/api/schedules/{}/rows", schedule.id);
    for (body, why) in [(json!({"item_id": sofa}), "a sofa"), (json!({"item_id": odd}), "a piece nobody has sorted"), (json!({"name": "Counter stool"}), "a stool typed by hand"), (json!({"name": "Pendant", "details": {"grout": "Gray"}}), "a column from another kind")] {
        assert_eq!(s.owner.post(&rows, body).await.status, 422, "{why}");
    }
    s.row(&schedule.id, json!({"item_id": sconce})).await;
    // The studio has the last word on what a piece is.
    let marked: Item = s.owner.patch(&format!("/api/items/{odd}"), json!({"schedule": "lighting"})).await.ok();
    assert_eq!(marked.schedule, Some(ScheduleKind::Lighting));
    let full = s.row(&schedule.id, json!({"item_id": odd})).await;
    assert_eq!(full.rows.len(), 2);
    let typed = s.row(&schedule.id, json!({"name": "Track, 4 ft"})).await;
    s.owner.patch(&format!("/api/schedule-rows/{}", typed.rows[2].id), json!({"name": "Dishwasher"})).await.is(422);
    let anything: Schedule = s.owner.post(&format!("/api/projects/{}/schedules", s.project), json!({"name": "Site extras", "prefix": "X"})).await.ok();
    assert_eq!(anything.kind, ScheduleKind::Other);
    s.row(&anything.id, json!({"item_id": sofa})).await;
}

#[tokio::test]
async fn a_line_says_who_makes_it_and_how_big_it_is_to_the_contractor_only() {
    let s = Studio::new().await;
    let sconce = s.item("Sconce", 10_000, 0, &[part("Sconce", &s.vendor("Lumen Trade"), 1000, 5_000)]);
    s.run("UPDATE items SET specs = '{\"Brand\":\"Lumen Trade\",\"Model\":\"LT-20\",\"Dimensions\":\"5 in round\",\"Dimmable\":\"Yes\",\"Backplate\":\"Solid\"}'");
    let schedule = s.lighting().await;
    let r = s.row(&schedule.id, json!({"item_id": sconce, "details": {"size": "6 in round", "watts": "4 W"}})).await.rows.remove(0);
    let says = |r: &ScheduleRow| r.details.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ");
    assert_eq!((says(&r).as_str(), r.spec.as_str()), ("brand=Lumen Trade dimming=Yes model=LT-20 size=6 in round watts=4 W", "Backplate: Solid"));
    let edit = format!("/api/schedule-rows/{}", r.id);
    let one: Schedule = s.owner.patch(&edit, json!({"details": {"watts": "", "temp": "2700K"}})).await.ok();
    assert_eq!(says(&one.rows[0]), "brand=Lumen Trade dimming=Yes model=LT-20 size=6 in round temp=2700K", "only what was sent changes");
    s.owner.patch(&edit, json!({"details": {"grout": "Gray"}})).await.is(422);

    let issue = format!("/api/schedules/{}/issue", schedule.id);
    s.owner.post(&issue, json!({"note": "", "reasons": []})).await.is(200);
    let seen: TradeHome = s.outside("trade", &s.project).await.get("/schedules").await.ok();
    assert_eq!(says(&seen.schedules[0].rows[0]), says(&one.rows[0]));
    assert!(seen.schedules[0].columns.iter().any(|c| c.key == "brand" && c.label == "Brand"));
    let changed: Schedule = s.owner.patch(&edit, json!({"details": {"model": "LT-21"}})).await.ok();
    assert_eq!(changed.changes[0].what, "Model LT-20 → LT-21");

    let offer: Proposal = s.owner.post(&format!("/api/projects/{}/proposals", s.project), json!({"item_ids": [sconce]})).await.ok();
    assert_eq!(offer.lines[0].detail, "Backplate: Solid, Dimensions: 5 in round, Dimmable: Yes", "a client can't shop it around");
}

/// A line can have its own photo. The contractor opens the ones that were issued to them and no others.
#[tokio::test]
async fn a_line_keeps_its_own_photo() {
    let s = Studio::new().await;
    let schedule = s.lighting().await;
    let (first, second, bill) = (coord::db::new_id(), coord::db::new_id(), coord::db::new_id());
    for (id, private) in [(&first, 0), (&second, 0), (&bill, 1)] {
        s.run(&format!("INSERT INTO files (id, name, mime, size, created, private) VALUES ('{id}', 'a.png', 'image/png', 1, 0, {private})"));
    }
    let rows = format!("/api/schedules/{}/rows", schedule.id);
    s.owner.post(&rows, json!({"name": "Can", "image": bill})).await.is(422);
    let r = s.row(&schedule.id, json!({"name": "Can", "image": first})).await.rows.remove(0);
    assert_eq!(r.image.as_ref(), Some(&first));
    s.owner.post(&format!("/api/schedules/{}/issue", schedule.id), json!({"note": "", "reasons": []})).await.is(200);
    let edit = format!("/api/schedule-rows/{}", r.id);
    s.owner.patch(&edit, json!({"image": bill})).await.is(422);
    let changed: Schedule = s.owner.patch(&edit, json!({"image": second})).await.ok();
    assert_eq!((changed.rows[0].image.as_ref(), changed.changes[0].what.as_str()), (Some(&second), "New photo"));
    let trade = s.outside("trade", &s.project).await;
    assert_ne!(trade.get(&format!("/files/{first}")).await.status, 404);
    assert_eq!(trade.get(&format!("/files/{second}")).await.status, 404, "not issued yet");
    let gone: Schedule = s.owner.patch(&edit, json!({"image": ""})).await.ok();
    assert_eq!(gone.rows[0].image, None);
}
