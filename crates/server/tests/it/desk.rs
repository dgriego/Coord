//! One project under way in a studio, for tests about billing, the Daybook and paper.
//! Its ids are plain words, so a test can add what it needs with a line of SQL.
use crate::access::studio_id;
use crate::world::{As, World};
use coord::db::Db;

pub struct Desk { pub w: World, pub sam: As, pub db: Db }

const START: &str = "
    UPDATE studio SET tz = 'UTC', address = '418 Alder Street', upfront_default = 450000, pay_instructions = 'Checks to Example Studio', billing = 'prepaid';
    INSERT INTO projects (id, name, code, color, client_name, address, status, rate, upfront, upfront_paid, contract_status, contract_signed, created, tax)
      VALUES ('hill', 'Hillside Residence', 'HILL', '#7b8b69', 'The Hollis family', '12 Hill Road', 'active', 15000, 450000, unixepoch(), 'signed', unixepoch(), unixepoch(), 82500);
    INSERT INTO rooms (id, project_id, name, position) VALUES ('living', 'hill', 'Living room', 1);
    INSERT INTO vendors (id, name) VALUES ('north', 'Northside Upholstery'), ('linen', 'Linen & Loom');
    INSERT INTO items (id, project_id, room_id, name, color, markup, freight, position, created)
      VALUES ('sofa', 'hill', 'living', 'Tight-back sofa, 96 in', '#7b8b69', 250000, 80000, 1, 1);
    INSERT INTO components (id, item_id, vendor_id, name, qty, unit, unit_cost, position)
      VALUES ('frame', 'sofa', 'north', 'Frame and labor', 1000, 'ea', 541000, 1), ('fabric', 'sofa', 'linen', 'Wren linen, Moss', 14000, 'yd', 18500, 2);
    UPDATE components SET com = 1 WHERE id = 'fabric';";

impl Desk {
    pub async fn new() -> Self {
        let w = World::new();
        let sam = w.owner("sam@example.com").await;
        let studio = studio_id(&w).await;
        let db = w.ctx.studio(&studio).unwrap();
        let desk = Self { w, sam, db };
        desk.sql(START).await;
        desk
    }
    pub async fn sql(&self, sql: &str) {
        let sql = sql.to_owned();
        self.db.write(move |c| Ok(c.execute_batch(&sql)?)).await.unwrap();
    }
    pub async fn one<T: rusqlite::types::FromSql + Send + 'static>(&self, sql: &str) -> T {
        let sql = sql.to_owned();
        self.db.read(move |c| Ok(c.query_row(&sql, [], |r| r.get(0))?)).await.unwrap()
    }
    /// The owner's own id.
    pub async fn me(&self) -> String {
        self.one("SELECT id FROM people ORDER BY rowid LIMIT 1").await
    }
    /// Billable hours for the owner.
    pub async fn hours(&self, hours: f64) {
        let id: String = coord::db::new_id();
        self.sql(&format!("INSERT INTO time_entries (id, project_id, person_id, task, day, time, billed) SELECT '{id}', 'hill', id, 'Design', date('now'), {0}, {0} FROM people ORDER BY rowid LIMIT 1", (hours * 3600.0) as i64)).await;
    }
    /// Money received for the first payment.
    pub async fn upfront(&self, cents: i64) {
        self.sql(&format!("INSERT INTO payments (id, project_id, kind, target_id, amount, note, day) VALUES ('{}', 'hill', 'upfront', 'hill', {cents}, 'Check', date('now'))", coord::db::new_id())).await;
    }
}
