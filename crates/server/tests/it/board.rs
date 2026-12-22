use crate::fixture::{Studio, part};
use coord::routes::board::lines_sql;
use coord_core::types::*;
use rusqlite::params;
use serde_json::json;
use std::collections::HashSet;
use std::time::{Duration, Instant};

const LINES: usize = 5_000;

/// 5,000 lines on 500 sent orders, for 40 vendors across 12 projects. Six of them are in trouble.
fn fill(s: &Studio) {
    s.db().write_now(|c| {
        c.execute_batch("INSERT INTO shipments (id, po_id, carrier, number) SELECT 'none', id, '', '' FROM pos WHERE 0")?;
        for v in 0..40 {
            c.execute("INSERT INTO vendors (id, name) VALUES (?, ?)", (format!("v{v}"), format!("Vendor {v}")))?;
        }
        for p in 0..12 {
            c.execute("INSERT INTO projects (id, name, code, color, status, client_name, created) VALUES (?1, ?2, ?2, '#112233', 'active', 'Client', 0)", (format!("p{p}"), format!("P{p}")))?;
            c.execute("INSERT INTO rooms (id, project_id, name, position) VALUES (?, ?, 'Room', 0)", (format!("r{p}"), format!("p{p}")))?;
        }
        let columns: Vec<Id> = c.prepare("SELECT id FROM board_columns WHERE stage <> 'to_order' ORDER BY position")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        for o in 0..LINES / 10 {
            c.execute("INSERT INTO pos (id, project_id, vendor_id, code, status, eta, created, sent) VALUES (?1, ?2, ?3, ?1, 'acknowledged', '2090-01-01', 0, 0)", (format!("o{o}"), format!("p{}", o % 12), format!("v{}", o % 40)))?;
            c.execute("INSERT INTO shipments (id, po_id, carrier, number, eta) VALUES (?1, ?2, 'UPS', '1', '2090-01-02')", (format!("s{o}"), format!("o{o}")))?;
        }
        for n in 0..LINES {
            let o = n / 10;
            c.execute(
                "INSERT INTO items (id, project_id, room_id, name, color, fixed_price, cleared, position, created) VALUES (?, ?, ?, ?, '#aabbcc', 1, 1, ?, 0)",
                params![format!("i{n}"), format!("p{}", o % 12), format!("r{}", o % 12), format!("Item {n}"), n],
            )?;
            c.execute(
                "INSERT INTO components (id, item_id, vendor_id, po_id, column_id, name, qty, position, damaged) VALUES (?, ?, ?, ?, ?, 'Part', 1000, 0, ?)",
                params![format!("k{n}"), format!("i{n}"), format!("v{}", o % 40), format!("o{o}"), columns[n % columns.len()], n % 900 == 7],
            )?;
        }
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn five_thousand_lines_are_quick_to_read_filter_and_page() {
    let s = Studio::new().await;
    fill(&s);
    let timed = |path: &'static str| { let owner = s.owner.clone(); async move {
        owner.get(path).await.is(200);
        let start = Instant::now();
        let b: Board = owner.get(path).await.ok();
        // Generous, for a busy machine and an unoptimized build. It's a few milliseconds in release.
        assert!(start.elapsed() < Duration::from_millis(400), "{path} took {:?}", start.elapsed());
        println!("{path} {:?}", start.elapsed());
        b
    } };
    let all = timed("/api/board").await;
    assert_eq!((all.total, all.flagged, all.lines.len()), (5_000, 6, 6 * 30));
    let trouble = timed("/api/board?flagged=1").await;
    assert_eq!((trouble.total, trouble.flagged, trouble.lines.len()), (6, 6, 6));
    let one = timed("/api/board?project=p3&vendor=v3&q=item").await;
    assert_eq!(one.total, one.columns.iter().map(|c| c.count).sum::<u32>());
    assert!(one.total > 0 && one.total < 100 && one.lines.iter().all(|l| l.project_id == "p3" && l.vendor_id.as_deref() == Some("v3")));
    assert_eq!(timed("/api/board?q=item%204999").await.total, 1);
    assert_eq!(timed("/api/board?q=%25").await.total, 0, "a percent sign is just a percent sign");
    let list = timed("/api/board?view=list&page=100").await;
    assert_eq!((list.total, list.lines.len()), (5_000, 50));
    assert_eq!(timed("/api/board?view=list&page=101").await.lines.len(), 0);

    // Paging through one column shows every line in it once.
    let column = &all.columns[1];
    let mut seen = HashSet::new();
    for page in 1.. {
        let b: Board = s.owner.get(&format!("/api/board?column={}&page={page}", column.id)).await.ok();
        assert!(b.lines.iter().all(|l| l.column_id == column.id));
        if b.lines.is_empty() {
            break;
        }
        assert!(b.lines.into_iter().all(|l| seen.insert(l.id)));
    }
    assert_eq!(seen.len(), column.count as usize);
}

/// The column page walks the column's index and stops after a page. Nothing reads or sorts a whole table.
#[tokio::test]
async fn a_column_page_uses_its_index() {
    let s = Studio::new().await;
    fill(&s);
    let sql = format!("EXPLAIN QUERY PLAN {}", lines_sql("k.column_id = :column AND j.status <> 'archived'", "k.rowid DESC LIMIT 30 OFFSET 0"));
    let sql = [(":column", "'c'"), (":today", "'2026-01-01'"), (":now", "0"), (":ack_days", "3")].iter().fold(sql, |sql, (name, value)| sql.replace(name, value));
    let plan = s.db().write_now(|c| Ok(c.prepare(&sql)?.query_map([], |r| r.get::<_, String>(3))?.collect::<Result<Vec<_>, _>>()?)).unwrap();
    assert!(plan.iter().any(|p| p.contains("components_column")), "{plan:#?}");
    assert!(!plan.iter().any(|p| p.contains("SCAN") || p.contains("TEMP B-TREE")), "{plan:#?}");
}

#[tokio::test]
async fn flags_say_what_is_wrong() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 1, 0, &[part("Rug", &s.vendor("Loom"), 1000, 1)]);
    s.clear(&[&rug]);
    let flag = async || s.owner.get("/api/board").await.ok::<Board>().lines[0].flag.clone();
    assert_eq!(flag().await, None);
    let po = s.ordered().await.remove(0);
    s.run("UPDATE studio SET ack_days = 5; UPDATE pos SET sent = sent - 4 * 86400");
    assert_eq!(flag().await, None);
    s.run("UPDATE pos SET sent = sent - 2 * 86400");
    assert_eq!(flag().await.as_deref(), Some("No acknowledgment in 6 days"));
    assert_eq!(s.po(&po.po.id).await.po.flag.as_deref(), Some("No acknowledgment in 6 days"));
    s.owner.post(&format!("/api/pos/{}/ack", po.po.id), json!({"eta": "2026-01-05"})).await.is(200);
    assert_eq!(flag().await.as_deref(), Some("Late"));
    s.advance(&s.component("Rug"), OrderStage::Received).await.is(200);
    assert_eq!(flag().await, None);
}

#[tokio::test]
async fn a_studio_shapes_its_own_columns() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 1, 0, &[part("Rug", &s.vendor("Loom"), 1000, 1)]);
    s.clear(&[&rug]);
    let po = s.ordered().await.remove(0);
    let columns: Vec<BoardColumn> = s.owner.post("/api/columns", json!({"name": "Backordered", "color": "#AA3355", "stage": "acknowledged"})).await.ok();
    let names = |c: &[BoardColumn]| c.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&columns)[2..4], ["Acknowledged", "Backordered"]);
    let mine = &columns[3];
    let id = s.component("Rug");
    let line: OrderLine = s.owner.post(&format!("/api/components/{id}/move"), json!({"column_id": mine.id})).await.ok();
    assert_eq!((line.stage, line.column_id.as_str(), line.po_code.as_deref()), (OrderStage::Acknowledged, mine.id.as_str(), Some("HILL-01")));
    assert_eq!(s.po(&po.po.id).await.po.status, PoStatus::Acknowledged);
    s.owner.post(&format!("/api/pos/{}/ack", po.po.id), json!({})).await.is(200);
    assert_eq!(s.owner.get("/api/board").await.ok::<Board>().lines[0].column_id, mine.id, "a column at the same stage is left alone");

    let moved: Vec<BoardColumn> = s.owner.patch(&format!("/api/columns/{}", mine.id), json!({"name": "On hold", "position": 0})).await.ok();
    assert_eq!((moved[0].name.as_str(), moved[0].count), ("On hold", 1));
    s.owner.delete(&format!("/api/columns/{}", columns[0].id)).await.is(409);
    let left: Vec<BoardColumn> = s.owner.delete(&format!("/api/columns/{}", mine.id)).await.ok();
    assert_eq!((left.len(), left[2].count), (7, 1), "its line went to Acknowledged");
    s.owner.post("/api/columns", json!({"name": "X", "color": "red", "stage": "sent"})).await.is(422);
}

#[tokio::test]
async fn archived_projects_leave_the_board() {
    let s = Studio::new().await;
    let rug = s.item("Rug", 1, 0, &[part("Rug", &s.vendor("Loom"), 1000, 1)]);
    s.clear(&[&rug]);
    assert_eq!(s.owner.get("/api/board").await.ok::<Board>().total, 1);
    s.run("UPDATE projects SET status = 'archived'");
    assert_eq!(s.owner.get("/api/board").await.ok::<Board>().total, 0);
}
