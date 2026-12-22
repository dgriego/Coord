use crate::desk::Desk;
use crate::world::As;
use coord_core::types::*;
use serde_json::json;

async fn read(who: &As, path: &str) -> Daybook {
    who.get(path).await.ok()
}
async fn find(d: &Desk, kind: CardKind) -> Option<Card> {
    let mut found: Vec<Card> = read(&d.sam, "/api/daybook").await.cards.into_iter().filter(|c| c.kind == kind).collect();
    assert!(found.len() <= 1, "{found:?}");
    found.pop()
}

/// The sofa's frame on a sent order, with the days it was sent and is due counted from today.
fn order(sent: i64, eta: Option<i64>) -> String {
    let eta = eta.map_or("NULL".into(), |e| format!("date('now', '{e} days')"));
    format!(
        "INSERT INTO pos (id, project_id, vendor_id, code, status, created, sent, eta) VALUES ('po', 'hill', 'north', 'HILL-01', 'sent', 1, unixepoch() - {sent} * 86400, {eta});
         UPDATE items SET cleared = 1, client = 'paid' WHERE id = 'sofa';
         UPDATE components SET po_id = 'po', column_id = (SELECT id FROM board_columns WHERE stage = 'sent') WHERE id = 'frame';"
    )
}

struct Case { kind: CardKind, starts: String, ends: &'static str, title: &'static str }

fn cases() -> Vec<Case> {
    let case = |kind, starts: &str, ends, title| Case { kind, starts: starts.into(), ends, title };
    let proposal = |status: &str| format!(
        "INSERT INTO proposals (id, project_id, version, status, tax, sent) VALUES ('prop', 'hill', 2, '{status}', 82500, unixepoch() - 9 * 86400);
         INSERT INTO proposal_lines (id, proposal_id, item_id, position, name, price, freight, decision) VALUES ('l1', 'prop', 'sofa', 0, 'Sofa', 1000000, 80000, iif('{status}' = 'signed', 'approved', 'pending'))");
    vec![
        case(CardKind::Cutting, "UPDATE components SET cfa = 'review', cfa_lot = '24-118' WHERE id = 'fabric'", "UPDATE components SET cfa = 'approved'", "Check the cutting for Wren linen"),
        case(CardKind::Damaged, "UPDATE components SET damaged = 1, receive_note = 'Leg is split' WHERE id = 'frame'", "UPDATE components SET damaged = 0", "Tight-back sofa arrived damaged"),
        case(CardKind::MissesInstall, &format!("{} UPDATE projects SET install_date = date('now', '10 days');", order(0, Some(16))), "UPDATE pos SET eta = date('now', '9 days')", "Tight-back sofa will miss install day"),
        case(CardKind::Late, &order(9, Some(-4)), "UPDATE components SET column_id = (SELECT id FROM board_columns WHERE stage = 'received')", "HILL-01 is 4 days late"),
        case(CardKind::NoAck, &order(6, None), "UPDATE pos SET status = 'acknowledged'", "Northside Upholstery hasn't confirmed HILL-01"),
        case(CardKind::Signed, &proposal("signed"), "UPDATE proposals SET status = 'paid'", "The Hollis family signed proposal 2"),
        case(CardKind::QuietClient, &proposal("sent"), "UPDATE proposals SET status = 'signed'; UPDATE proposals SET status = 'paid'", "Proposal 2 has been with the Hollis family for 9 days"),
        case(CardKind::ReadyToOrder, "UPDATE items SET cleared = 1; UPDATE components SET column_id = (SELECT id FROM board_columns WHERE stage = 'to_order')", "UPDATE components SET column_id = (SELECT id FROM board_columns WHERE stage = 'sent')", "2 things are ready to order"),
        case(CardKind::Declined, "UPDATE items SET client = 'declined', client_note = 'Too heavy for the room.'", "UPDATE items SET client = 'proposed'", "The Hollis family said no to Tight-back sofa"),
        case(CardKind::Onboarding, "UPDATE projects SET status = 'pending', contract_status = 'draft'", "UPDATE projects SET contract_status = 'sent', contract_sent = unixepoch()", "Send the Hollis family the contract"),
        case(CardKind::Freight, "UPDATE items SET freight_actual = 84500", "UPDATE items SET freight_decision = 'absorb'", "Tight-back sofa freight came in $45.00 over"),
        case(CardKind::OverBudget, "UPDATE rooms SET budget = 900000", "UPDATE rooms SET budget = 1200000", "Living room is $1,000.00 over budget"),
        case(CardKind::Task, "INSERT INTO tasks (id, project_id, name, due, created) VALUES ('t', 'hill', 'Measure the stair', date('now', '3 days'), 1)", "UPDATE tasks SET done = 1", "Measure the stair"),
    ]
}

#[tokio::test]
async fn every_card_appears_when_it_should_and_leaves_when_it_is_settled() {
    for case in cases() {
        let d = Desk::new().await;
        assert!(find(&d, case.kind).await.is_none(), "{:?} on a quiet day", case.kind);
        d.sql(&case.starts).await;
        let card = find(&d, case.kind).await.unwrap_or_else(|| panic!("{:?} never came", case.kind));
        assert_eq!(card.title, case.title);
        assert!(card.key.starts_with(case.kind.as_str()) && !card.detail.is_empty() && !format!("{}{}", card.title, card.detail).contains('!'), "{card:?}");
        // The project's own page says the same.
        let hub: Hub = d.sam.get("/api/projects/hill").await.ok();
        assert!(hub.cards.iter().any(|c| c.key == card.key), "{:?} on the hub", case.kind);
        d.sql(case.ends).await;
        assert!(find(&d, case.kind).await.is_none(), "{:?} stayed", case.kind);
        // Nothing nags about a project that's put away.
        d.sql(&format!("UPDATE projects SET status = 'archived'; {}", if case.kind == CardKind::Task { "UPDATE tasks SET done = NULL" } else { "" })).await;
        assert!(read(&d.sam, "/api/daybook").await.cards.is_empty());
    }
}

#[tokio::test]
async fn prepaid_hours_running_out() {
    let d = Desk::new().await;
    d.upfront(450_000).await;
    d.hours(23.0).await;
    assert!(find(&d, CardKind::HoursLow).await.is_none());
    d.hours(4.0).await;
    assert_eq!(find(&d, CardKind::HoursLow).await.unwrap().title, "Hillside Residence has 3 h of prepaid time left");
    // 35 billable hours is 5 h past the first payment, as the policy says.
    d.hours(8.0).await;
    assert_eq!(find(&d, CardKind::HoursLow).await.unwrap().title, "Hillside Residence is 5 h past its retainer");
    d.sam.post("/api/projects/hill/invoices", json!({"is_final": false})).await.is(200);
    assert!(find(&d, CardKind::HoursLow).await.is_none(), "invoiced, so there is nothing to do");
}

#[tokio::test]
async fn a_forgotten_timer_only_bothers_the_person_who_forgot_it() {
    let d = Desk::new().await;
    let lee = d.w.teammate(&d.sam, "lee@example.com", true).await;
    d.sql("INSERT INTO timers (person_id, project_id, task, started) SELECT id, 'hill', 'Sourcing', unixepoch() - 14 * 3600 - 60 FROM people ORDER BY rowid LIMIT 1").await;
    let card = find(&d, CardKind::LongTimer).await.unwrap();
    assert_eq!((card.title.as_str(), card.assignee), ("Your timer has been on for 14 hours", Some(d.me().await)));
    assert!(read(&lee, "/api/daybook").await.cards.is_empty());
    assert!(d.sam.get("/api/projects/hill").await.ok::<Hub>().cards.is_empty());
}

#[tokio::test]
async fn someone_who_cannot_see_costs_gets_no_cost_and_no_card_they_cannot_settle() {
    let d = Desk::new().await;
    let lee = d.w.teammate(&d.sam, "lee@example.com", false).await;
    d.upfront(450_000).await;
    d.hours(40.0).await;
    for case in cases().iter().filter(|c| matches!(c.kind, CardKind::ReadyToOrder | CardKind::Freight | CardKind::Cutting | CardKind::OverBudget)) {
        d.sql(&case.starts).await;
    }
    let kinds = |cards: &[Card]| cards.iter().map(|c| c.kind).collect::<Vec<_>>();
    let sam = kinds(&read(&d.sam, "/api/daybook").await.cards);
    for kind in [CardKind::ReadyToOrder, CardKind::Freight, CardKind::HoursLow] {
        assert!(sam.contains(&kind), "{kind:?}");
    }
    let reply = lee.get("/api/daybook").await;
    let words = String::from_utf8(reply.bytes.clone()).unwrap();
    assert_eq!(kinds(&reply.ok::<Daybook>().cards), [CardKind::Cutting, CardKind::OverBudget]);
    // What the sofa's halves cost, alone and together, in cents and in dollars.
    for cost in ["541000", "18500", "259000", "800000", "5,410", "2,590", "8,000.00"] {
        assert!(!words.contains(cost), "{cost} in {words}");
    }
    let hub: Hub = lee.get("/api/projects/hill").await.ok();
    assert_eq!(kinds(&hub.cards), [CardKind::Cutting, CardKind::OverBudget]);
}

#[tokio::test]
async fn putting_a_card_away_is_only_for_you_and_only_for_now() {
    let d = Desk::new().await;
    let lee = d.w.teammate(&d.sam, "lee@example.com", true).await;
    d.sql("INSERT INTO tasks (id, name, priority, created) VALUES ('t', 'Renew the trade account', 'high', 1)").await;
    let snooze = |body| d.sam.post("/api/daybook/snooze", body);
    snooze(json!({"key": "task:t"})).await.is(204);
    let mine = read(&d.sam, "/api/daybook").await;
    assert_eq!((mine.cards.len(), mine.snoozed), (0, 1));
    assert_eq!(read(&lee, "/api/daybook").await.cards.len(), 1);
    d.sql("UPDATE snoozes SET until = date('now')").await;
    assert_eq!(read(&d.sam, "/api/daybook").await.cards.len(), 1, "back the next morning");
    snooze(json!({"key": "task:t", "until": "2020-01-01"})).await.is(422);
    snooze(json!({"key": "nonsense"})).await.is(422);

    snooze(json!({"key": "task:t"})).await.is(204);
    d.sam.delete("/api/daybook/snooze/task:t").await.is(204);
    let back: Daybook = d.sam.get("/api/daybook").await.ok();
    assert_eq!((back.cards.len(), back.snoozed), (1, 0));
}

#[tokio::test]
async fn mine_is_what_i_was_given_and_what_happens_on_my_projects() {
    let d = Desk::new().await;
    let lee = d.w.teammate(&d.sam, "lee@example.com", true).await;
    d.sql("INSERT INTO tasks (id, project_id, name, priority, assignee, created) SELECT 'a', NULL, 'For Lee', 'high', id, 1 FROM people WHERE name LIKE 'Lee%';
           INSERT INTO tasks (id, project_id, name, priority, assignee, created) SELECT 'b', 'hill', 'For Sam', 'high', id, 2 FROM people WHERE name LIKE 'Sam%';
           INSERT INTO tasks (id, project_id, name, priority, created) VALUES ('c', 'hill', 'For anyone', 'high', 3), ('d', NULL, 'Tidy up', 'high', 4)").await;
    let titles = async |who: &As| { let mut t: Vec<String> = read(who, "/api/daybook?mine=1").await.cards.into_iter().map(|c| c.title).collect(); t.sort(); t };
    assert_eq!(titles(&lee).await, ["For Lee"]);
    d.sql("INSERT INTO project_team SELECT 'hill', id FROM people WHERE name LIKE 'Lee%'").await;
    assert_eq!(titles(&lee).await, ["For Lee", "For anyone"]);
    d.sql("UPDATE projects SET lead = (SELECT id FROM people WHERE name LIKE 'Sam%')").await;
    assert_eq!(titles(&d.sam).await, ["For Sam", "For anyone"]);
    assert_eq!(read(&lee, "/api/daybook").await.cards.len(), 4, "the whole studio's list has everything");
}

#[tokio::test]
async fn the_most_pressing_thing_comes_first() {
    let d = Desk::new().await;
    d.sql(&format!("{} UPDATE projects SET install_date = date('now', '3 days');
        UPDATE components SET cfa = 'review' WHERE id = 'fabric'; UPDATE rooms SET budget = 1;
        INSERT INTO tasks (id, project_id, name, due, created) VALUES ('late', 'hill', 'Overdue', date('now', '-2 days'), 1), ('soon', 'hill', 'Soon', date('now', '2 days'), 1)", order(1, Some(8)))).await;
    let kinds: Vec<_> = read(&d.sam, "/api/daybook").await.cards.into_iter().map(|c| (c.kind, c.task.map(|t| t.id))).collect();
    let task = |id: &str| (CardKind::Task, Some(id.to_owned()));
    assert_eq!(kinds, [(CardKind::MissesInstall, None), (CardKind::Cutting, None), task("late"), task("soon"), (CardKind::OverBudget, None)]);

    // The sidebar counts what waits, and a task only once it's overdue.
    let projects: Vec<ProjectCard> = d.sam.get("/api/projects").await.ok();
    assert_eq!(projects[0].needs, 4);
}

#[tokio::test]
async fn fabric_on_its_way_to_a_workroom_goes_by_its_own_name() {
    let d = Desk::new().await;
    d.sql(&order(1, Some(1)).replace("WHERE id = 'frame'", "WHERE id = 'fabric'")).await;
    assert_eq!(read(&d.sam, "/api/daybook").await.arriving[0].text, "Wren linen from Northside Upholstery, tomorrow");
}

#[tokio::test]
async fn good_news_arrivals_and_what_was_cleared() {
    let d = Desk::new().await;
    d.sql(&format!("{} UPDATE pos SET status = 'acknowledged';
        INSERT INTO activity (project_id, at, who, text, target, good) VALUES ('hill', unixepoch() - 60, 'The Hollis family', 'signed proposal 2', 'proposal:p', 1), ('hill', unixepoch() - 90000, 'Old', 'news', NULL, 1)", order(1, Some(1)))).await;
    d.sql("UPDATE components SET cfa = 'review', cfa_lot = 'A', po_id = 'po' WHERE id = 'fabric'; INSERT INTO tasks (id, name, created) VALUES ('t', 'Call', 1)").await;
    let before = read(&d.sam, "/api/daybook").await;
    assert_eq!(before.good_news.iter().map(|g| g.text.as_str()).collect::<Vec<_>>(), ["The Hollis family signed proposal 2"]);
    assert_eq!(before.arriving[0].text, "Tight-back sofa from Northside Upholstery, tomorrow");
    assert_eq!((before.arriving[0].target.as_deref(), before.cleared_today), (Some("po:po"), 0));

    // Through the real buttons, so a change in how they're logged shows up here.
    d.sam.post("/api/components/fabric/cfa", json!({"approve": true})).await.is(200);
    d.sam.patch("/api/tasks/t", json!({"done": true})).await.is(200);
    d.sam.post("/api/receive", json!({"component_ids": ["frame"], "damaged": false, "note": ""})).await.is(200);
    assert_eq!(read(&d.sam, "/api/daybook").await.cleared_today, 3);
}

/// Three hundred orders shouldn't cost more questions than three.
#[tokio::test]
async fn a_busy_studio_is_still_quick() {
    let d = Desk::new().await;
    d.sql("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 600)
             INSERT INTO items (id, project_id, room_id, name, color, markup, position, created, client, cleared) SELECT 'x' || i, 'hill', 'living', 'Chair ' || i, '#000000', 0, i, i, 'paid', 1 FROM n;
           INSERT INTO pos (id, project_id, vendor_id, code, status, created, sent, eta) SELECT 'po' || id, 'hill', 'north', 'P' || id, 'sent', 1, unixepoch() - 864000, date('now', '-1 days') FROM items WHERE id LIKE 'x%';
           INSERT INTO components (id, item_id, vendor_id, po_id, column_id, name, qty, unit_cost, position) SELECT 'k' || i.id, i.id, 'north', 'po' || i.id, (SELECT id FROM board_columns WHERE stage = 'sent'), i.name, 1000, 100, 0 FROM items i WHERE id LIKE 'x%';
           UPDATE rooms SET budget = 1").await;
    read(&d.sam, "/api/daybook").await;
    let start = std::time::Instant::now();
    let cards = read(&d.sam, "/api/daybook").await.cards.len();
    let took = start.elapsed();
    assert_eq!(cards, 601);
    assert!(took.as_millis() < 250, "{took:?}");
}

#[tokio::test]
async fn a_claim_and_a_held_bolt_say_when_time_runs_out() {
    let d = Desk::new().await;
    let detail = async |kind| find(&d, kind).await.unwrap().detail;
    d.sql("UPDATE components SET damaged = 1, received = unixepoch() WHERE id = 'frame'").await;
    let soon = detail(CardKind::Damaged).await;
    assert!(soon.contains("only take claims for 2 working days, so ask Northside Upholstery for a replacement by "), "{soon}");
    d.sql("UPDATE components SET received = unixepoch() - 8 * 86400 WHERE id = 'frame'").await;
    assert!(detail(CardKind::Damaged).await.contains("those are over. Ask Northside Upholstery today"));

    d.sql("INSERT INTO files (id, name, mime, size, created) VALUES ('cut', 'cut.png', 'image/png', 1, unixepoch());
           UPDATE components SET cfa = 'review', cutting_file = 'cut' WHERE id = 'fabric'").await;
    assert!(detail(CardKind::Cutting).await.contains("Most mills hold the bolt 10 working days, so answer by "));
    d.sql("UPDATE files SET created = unixepoch() - 20 * 86400 WHERE id = 'cut'").await;
    assert!(detail(CardKind::Cutting).await.contains("ask if they still have it"));
}
