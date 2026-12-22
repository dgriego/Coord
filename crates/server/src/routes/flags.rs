//! What needs attention on an order, in a few words. One rule, for the board and for purchase orders.
//! These pieces of SQL expect `k` (components), `b` (its board column), `p` (its PO) and `:today`, `:now`, `:ack_days`.
use crate::db::{now, today};
use crate::error::Res;
use coord_core::types::Day;
use rusqlite::{Connection, ToSql};

/// When it should arrive: the shipment knows best, then what the vendor promised.
pub const ETA: &str = "COALESCE((SELECT MAX(s.eta) FROM shipments s WHERE s.po_id = k.po_id AND s.eta IS NOT NULL), p.eta)";

/// The most pressing one wins.
pub fn flag() -> String {
    format!(
        "CASE
          WHEN k.damaged THEN 'Damaged'
          WHEN k.cfa = 'review' THEN 'Cutting to approve'
          WHEN b.stage NOT IN ('to_order', 'received', 'installed') AND {ETA} < :today THEN 'Late'
          WHEN p.status = 'sent' AND p.sent <= :now - :ack_days * 86400 THEN 'No acknowledgment in ' || ((:now - p.sent) / 86400) || CASE (:now - p.sent) / 86400 WHEN 1 THEN ' day' ELSE ' days' END
        END"
    )
}

/// Most pressing first, matching `flag`.
const ORDER: [&str; 4] = ["Damaged", "Cutting", "Late", "No"];

pub fn rank(flag: &str) -> usize {
    ORDER.iter().position(|o| flag.starts_with(o)).unwrap_or(ORDER.len())
}

/// What the flags are measured against.
pub struct Clock { today: Day, now: i64, ack_days: u32 }

impl Clock {
    pub fn read(c: &Connection) -> Res<Self> {
        let ack_days = c.prepare_cached("SELECT ack_days FROM studio")?.query_row([], |r| r.get(0))?;
        Ok(Self { today: today(c)?, now: now().0, ack_days })
    }
    pub fn params(&self) -> Vec<(&'static str, &dyn ToSql)> {
        vec![(":today", &self.today), (":now", &self.now), (":ack_days", &self.ack_days)]
    }
}
