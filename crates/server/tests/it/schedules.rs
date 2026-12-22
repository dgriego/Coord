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
    assert_eq!((r.tag.as_str(), r.name.as_str(), r.location.as_str(), r.qty, r.finish.as_str(), r.spec.as_str(), r.notes.as_str()), ("L-1", "Sconce", "Living room", 2, "Brass", "Bulb: E12", ""));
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
