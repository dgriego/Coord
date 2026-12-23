use crate::projects::{active, hub, item, order, project, sql, vendor};
use crate::world::{As, World};
use coord_core::types::*;
use serde_json::{Value, json};

async fn time(who: &As, project: &str) -> (TimeSummary, Vec<TimeEntry>) {
    let v = who.get(&format!("/api/projects/{project}/time")).await.is(200).json();
    (serde_json::from_value(v["summary"].clone()).unwrap(), serde_json::from_value(v["entries"].clone()).unwrap())
}

fn time_in(minutes: i64, billable: bool) -> Value {
    json!({"task": "Drawings", "day": "2026-12-01", "time": minutes * 60, "billable": billable})
}

const HOUR: i64 = 3600;

#[tokio::test]
async fn time_rounds_up_per_entry_and_keeps_its_rounding() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let id = active(&w, &sam, "Oak").await.project.id;
    let at = format!("/api/projects/{id}/time");
    let first: TimeEntry = sam.post(&at, time_in(52, true)).await.ok();
    assert_eq!((first.time, first.billed), (Secs(52 * 60), Secs(HOUR)));
    // Two short entries are two quarter hours, not one.
    sam.post(&at, time_in(5, true)).await.is(200);
    sam.post(&at, time_in(5, true)).await.is(200);
    sam.post(&at, time_in(90, false)).await.is(200);
    let (s, _) = time(&sam, &id).await;
    assert_eq!((s.total, s.billable, s.unbilled), (Secs((52 + 5 + 5 + 90) * 60), Secs(HOUR + 1800), Secs(HOUR + 1800)));

    sam.patch("/api/studio", json!({"increment_min": 60})).await.is(200);
    assert_eq!(time(&sam, &id).await.0.billable, Secs(HOUR + 1800), "past hours never shift");
    let same: TimeEntry = sam.patch(&format!("/api/time/{}", first.id), json!({"task": "Plans", "time": 52 * 60})).await.ok();
    assert_eq!((same.task.as_str(), same.billed), ("Plans", Secs(HOUR)));
    let longer: TimeEntry = sam.patch(&format!("/api/time/{}", first.id), json!({"time": 62 * 60})).await.ok();
    assert_eq!(longer.billed, Secs(HOUR + 900), "a correction rounds by the increment it was logged with");
    assert_eq!(sam.post(&at, time_in(61, true)).await.ok::<TimeEntry>().billed, Secs(2 * HOUR));
}

#[tokio::test]
async fn time_that_is_not_billable_only_counts_in_the_total() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let id = active(&w, &sam, "Oak").await.project.id;
    let e: TimeEntry = sam.post(&format!("/api/projects/{id}/time"), time_in(20, true)).await.ok();
    sam.patch(&format!("/api/time/{}", e.id), json!({"billable": false})).await.is(200);
    assert_eq!(time(&sam, &id).await.0.billable, Secs(0));
    let back: TimeEntry = sam.patch(&format!("/api/time/{}", e.id), json!({"billable": true})).await.ok();
    assert_eq!(back.billed, Secs(1800));
}

#[tokio::test]
async fn the_first_payment_covers_hours_only_when_prepaid() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let id = active(&w, &sam, "Oak").await.project.id;
    sam.post(&format!("/api/projects/{id}/time"), time_in(35 * 60, true)).await.is(200);
    let s = time(&sam, &id).await.0;
    assert_eq!((s.covered, s.used), (None, None), "no rate yet");
    sam.patch(&format!("/api/projects/{id}"), json!({"rate": 15_000, "budget": 60 * HOUR})).await.is(200);
    assert_eq!(time(&sam, &id).await.0.covered, Some(Secs(0)), "nothing received yet");
    // Paid in two parts. A proposal's payment isn't design time.
    sql(&w, &format!("INSERT INTO payments VALUES ('a', '{id}', 'upfront', '{id}', 400000, '', '2026-01-01'), ('b', '{id}', 'upfront', '{id}', 50000, '', '2026-01-02'), ('c', '{id}', 'proposal', 'p', 999900, '', '2026-01-02')")).await;
    let s = time(&sam, &id).await.0;
    assert_eq!((s.covered, s.used, s.budget), (Some(Secs(30 * HOUR)), Some(Secs(35 * HOUR)), Some(Secs(60 * HOUR))));
    for mode in ["held", "flat", "plain"] {
        sam.patch("/api/studio", json!({"billing": mode})).await.is(200);
        assert_eq!(time(&sam, &id).await.0.covered, None, "{mode}");
    }
}

#[tokio::test]
async fn people_change_their_own_time_and_owners_change_anyones() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", true).await;
    let id = active(&w, &sam, "Oak").await.project.id;
    let at = format!("/api/projects/{id}/time");
    let (sams, lees): (TimeEntry, TimeEntry) = (sam.post(&at, time_in(60, true)).await.ok(), lee.post(&at, time_in(60, true)).await.ok());
    lee.patch(&format!("/api/time/{}", sams.id), json!({"time": 60})).await.is(403);
    lee.delete(&format!("/api/time/{}", sams.id)).await.is(403);
    lee.patch(&format!("/api/time/{}", lees.id), json!({"time": 30 * 60})).await.is(200);
    sam.patch(&format!("/api/time/{}", lees.id), json!({"time": 45 * 60})).await.is(200);

    let mut for_other = time_in(60, true);
    for_other["person"] = json!(sams.person);
    lee.post(&at, for_other.clone()).await.is(403);
    for_other["person"] = json!(lees.person);
    assert_eq!(sam.post(&at, for_other.clone()).await.ok::<TimeEntry>().person, lees.person);
    for_other["person"] = json!("nobody");
    sam.post(&at, for_other).await.is(422);

    sql(&w, &format!("INSERT INTO invoices (id, project_id, number, created) VALUES ('inv', '{id}', 12, 1); UPDATE time_entries SET invoice_id = 'inv' WHERE id = '{}'", sams.id)).await;
    let r = sam.patch(&format!("/api/time/{}", sams.id), json!({"time": 60})).await.is(409);
    assert!(r.json()["message"].as_str().unwrap().contains("invoice 12"));
    sam.delete(&format!("/api/time/{}", sams.id)).await.is(409);
    let s = time(&sam, &id).await.0;
    assert_eq!((s.billable.0 - s.unbilled.0, s.billable), (HOUR, Secs(2 * HOUR + 45 * 60)));
    lee.delete(&format!("/api/time/{}", lees.id)).await.is(204);
}

#[tokio::test]
async fn impossible_times_are_refused() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let id = project(&sam, "Oak").await.project.id;
    let at = format!("/api/projects/{id}/time");
    for (field, bad) in [("time", json!(0)), ("time", json!(-60)), ("time", json!(1_000_000_001)), ("day", json!("")), ("day", json!("2026-02-30"))] {
        let mut b = time_in(60, true);
        b[field] = bad;
        assert_eq!(sam.post(&at, b).await.is(422).json()["field"], field);
    }
    sam.post("/api/projects/none/time", time_in(60, true)).await.is(404);
}

#[tokio::test]
async fn starting_a_timer_stops_and_saves_the_other() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let lee = w.teammate(&sam, "lee@example.com", false).await;
    let (oak, elm) = (project(&sam, "Oak").await.project.id, project(&sam, "Elm").await.project.id);
    let start = async |who: &As, id: &str, task: &str| who.post("/api/timer", json!({"project_id": id, "task": task})).await.ok::<Timer>();
    start(&sam, &oak, "Drawings").await;
    start(&lee, &oak, "Samples").await;
    sql(&w, "UPDATE timers SET started = started - 1000").await;
    let again = start(&sam, &oak, "Drawings").await;
    assert!(time(&sam, &oak).await.1.is_empty(), "a second click changes nothing");

    start(&sam, &elm, "Sourcing").await;
    let (_, saved) = time(&sam, &oak).await;
    assert_eq!((saved.len(), saved[0].task.as_str(), saved[0].billed), (1, "Drawings", Secs(1800)));
    assert!((1000..1010).contains(&saved[0].time.0), "started at {}", again.started.0);
    let me: Me = sam.get("/api/me").await.ok();
    assert_eq!(me.timer.unwrap().project_id, elm);
    assert!(lee.get("/api/me").await.ok::<Me>().timer.is_some(), "everyone has their own");

    sql(&w, "UPDATE timers SET started = started - 60").await;
    let e: Option<TimeEntry> = sam.post("/api/timer/stop", json!({"task": "Trade show", "discard": false})).await.ok();
    assert_eq!(e.unwrap().task, "Trade show");
    let none: Option<TimeEntry> = sam.post("/api/timer/stop", json!({"discard": false})).await.ok();
    assert!(none.is_none());
    let thrown: Option<TimeEntry> = lee.post("/api/timer/stop", json!({"discard": true})).await.ok();
    assert!(thrown.is_none());
    assert_eq!(time(&sam, &oak).await.1.len(), 1);
    assert!(lee.get("/api/me").await.ok::<Me>().timer.is_none());
}

#[tokio::test]
async fn under_a_minute_is_never_saved() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let (oak, elm) = (project(&sam, "Oak").await.project.id, project(&sam, "Elm").await.project.id);
    let start = async |id: &str| sam.post("/api/timer", json!({"project_id": id, "task": "Drawings"})).await.is(200);
    let stop = async || sam.post("/api/timer/stop", json!({"discard": false})).await.ok::<Option<TimeEntry>>();
    // Stopped by hand, stopped by starting another, and with a clock that was set back.
    start(&oak).await;
    assert!(stop().await.is_none());
    start(&oak).await;
    start(&elm).await;
    sql(&w, "UPDATE timers SET started = started + 600").await;
    assert!(stop().await.is_none());
    assert!(sam.get("/api/me").await.ok::<Me>().timer.is_none(), "it still stops");
    assert!(time(&sam, &oak).await.1.is_empty() && time(&sam, &elm).await.1.is_empty());

    start(&oak).await;
    sql(&w, "UPDATE timers SET started = started - 60").await;
    assert!(stop().await.unwrap().time.0 >= 60);
}

#[tokio::test]
async fn a_timer_left_on_past_midnight_counts_on_the_day_it_started() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let oak = project(&sam, "Oak").await.project.id;
    sam.post("/api/timer", json!({"project_id": oak, "task": ""})).await.is(200);
    // 11 pm on March 3 in Los Angeles is already March 4 in London.
    sql(&w, "UPDATE timers SET started = unixepoch('2026-03-04 07:00:00')").await;
    let e: Option<TimeEntry> = sam.post("/api/timer/stop", json!({"discard": false})).await.ok();
    assert_eq!(e.unwrap().day, "2026-03-03");
}

#[tokio::test]
async fn studio_tasks_are_open_first_and_project_tasks_live_on_the_hub() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let h = project(&sam, "Oak").await;
    let add = async |b: Value| sam.post("/api/tasks", b).await.ok::<Task>();
    let taxes = add(json!({"name": "Taxes", "due": "2027-01-15"})).await;
    add(json!({"name": "Website"})).await;
    add(json!({"name": "Renew insurance", "due": "2027-01-02", "priority": "high"})).await;
    let site = add(json!({"name": "Measure the stairs", "project_id": h.project.id})).await;
    let names = async || sam.get("/api/tasks").await.ok::<Vec<Task>>().into_iter().map(|t| t.name).collect::<Vec<_>>();
    assert_eq!(names().await, ["Renew insurance", "Taxes", "Website"]);
    let done: Task = sam.patch(&format!("/api/tasks/{}", taxes.id), json!({"done": true})).await.ok();
    assert_eq!(names().await, ["Renew insurance", "Website", "Taxes"]);
    assert_eq!(sam.patch(&format!("/api/tasks/{}", taxes.id), json!({"done": true, "name": "Tax"})).await.ok::<Task>().done, done.done);
    assert_eq!(sam.patch(&format!("/api/tasks/{}", taxes.id), json!({"done": false, "due": ""})).await.ok::<Task>().due, None);

    assert_eq!(hub(&sam, &h.project.id).await.tasks[0].name, "Measure the stairs");
    sam.patch(&format!("/api/tasks/{}", site.id), json!({"done": true})).await.is(200);
    let h = hub(&sam, &h.project.id).await;
    assert!(h.tasks.is_empty());
    assert_eq!(h.activity[0].text, "finished “Measure the stairs”");
    sam.delete(&format!("/api/tasks/{}", site.id)).await.is(204);
}

#[tokio::test]
async fn a_task_can_point_at_something_in_its_own_project() {
    let w = World::new();
    let sam = w.owner("sam@example.com").await;
    let (h, other) = (active(&w, &sam, "Oak").await, project(&sam, "Elm").await);
    let (sofa, v) = (item(&sam, &h, "Sofa", 100).await, vendor(&sam, "Linen & Loom").await);
    order(&w, &h, &sofa.components[0].id, "OAK-01", "sent", &v.id).await;
    let link = |project: &str, kind: &str, id: &str| json!({"name": "Chase it", "project_id": project, "link_kind": kind, "link_id": id});
    let t: Task = sam.post("/api/tasks", link(&h.project.id, "item", &sofa.id)).await.ok();
    assert_eq!((t.link_kind, t.link_label.as_deref()), (Some(LinkKind::Item), Some("Sofa")));
    let t: Task = sam.post("/api/tasks", link(&h.project.id, "po", "OAK-01")).await.ok();
    assert_eq!((t.link_kind, t.link_label.as_deref()), (Some(LinkKind::Po), Some("OAK-01")));
    sam.post("/api/tasks", link(&other.project.id, "item", &sofa.id)).await.is(422);
    sam.post("/api/tasks", json!({"name": "Half a link", "link_kind": "item"})).await.is(422);
    sam.post("/api/tasks", json!({"name": "For no one", "assignee": "nobody"})).await.is(422);
}
