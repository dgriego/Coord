//! The rest of the studio: seven other projects and about three hundred lines on order.
use super::seed::{About, JO, LEE, Part, SAM, Seed, Thing, pay_invoice};
use super::setup::{Client, Shop, project, room};
use crate::error::Res;
use crate::routes::{invoices, signing};
use coord_core::types::*;

const LINES: usize = 50;
const PIECES: [(&str, &str, i64); 24] = [
    ("Lounge chair", "#8a7a66", 142_000), ("Linen pillow", "#d9cfbd", 9_400), ("Brass cabinet pull", "#b8955a", 2_850), ("Wool throw", "#9a8f9f", 16_500), ("Side table", "#6d523c", 48_000), ("Console", "#8c6a49", 126_000),
    ("Bar stool", "#4f4a45", 39_500), ("Floor lamp", "#c9b48a", 58_000), ("Arched mirror", "#cfd3d1", 71_000), ("Bench cushion", "#7d93ad", 22_400), ("Roman shade", "#e2dccd", 34_800), ("Bath towel set", "#f0ece2", 8_600),
    ("Wall sconce", "#b08a4e", 27_500), ("Dining chair", "#5a4a3c", 41_200), ("Area rug", "#a89a86", 214_000), ("Ottoman", "#a46a5a", 63_000), ("Bookcase", "#7a5a3f", 188_000), ("Planter", "#8d8f86", 14_200),
    ("Picture light", "#a8873f", 19_900), ("Vanity faucet", "#b9b4aa", 46_300), ("Subway tile, 2 × 8", "#dfe3dc", 1_150), ("Grasscloth wallcovering", "#c8b994", 12_700), ("Headboard", "#b7a9a0", 97_000), ("Desk chair", "#3f4a46", 52_500),
];
const VENDORS: [&str; 12] = ["north", "linen", "bright", "field", "harbor", "stitch", "coast", "stone", "cabinet", "oakwell", "marlow", "vale"];

/// The same "random" numbers every time.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = (self.0 * 9_301 + 49_297) % 233_280;
        usize::try_from(self.0).unwrap_or(0) * sides / 233_280
    }
}

/// How far along an order is.
#[derive(Clone, Copy)]
enum Stage { Sent, Acknowledged, Making, Backordered, Shipped, Workroom, Received, Installed }

const EARLY: [Stage; 12] = [Stage::Sent, Stage::Acknowledged, Stage::Acknowledged, Stage::Making, Stage::Making, Stage::Making, Stage::Backordered, Stage::Shipped, Stage::Workroom, Stage::Received, Stage::Received, Stage::Received];
const LATE: [Stage; 4] = [Stage::Received, Stage::Installed, Stage::Installed, Stage::Installed];

pub fn build(s: &Seed, shop: &Shop) -> Res<()> {
    let mut dice = Dice(7);
    let client = |name, code, color, house, client, address, lead, team, install, pinned| Client { name, code, color, house, client, address, lead, team, install, upfront: 450_000, tax: 0, started: 90, pinned };
    let lake = active(s, shop, &mut dice, &client("Lakeview Condo", "LAKE", "#6d7f99", HouseStyle::Modern, "A. Moreau", "88 Shore Drive, Unit 9", JO, &[JO, LEE], Some(18), true), &EARLY, &["Great room", "Balcony", "Guest bedroom"])?;
    lakeview(s, shop, &lake)?;
    let elm = active(s, shop, &mut dice, &client("Elm Street Kitchen", "ELM", "#c9a27a", HouseStyle::Colonial, "The Shepherd family", "340 Elm Street", SAM, &[SAM], Some(60), true), &EARLY, &["Kitchen", "Pantry", "Powder room"])?;
    elm_street(s, shop, &elm)?;
    oak_lane(s)?;
    let pier = active(s, shop, &mut dice, &client("Pier 9 Loft", "PIER", "#8a7fa8", HouseStyle::Building, "K. Tanaka", "9 Pier Street, Loft 4", JO, &[JO], Some(75), false), &EARLY, &["Main floor", "Mezzanine"])?;
    pier_nine(s, shop, &pier)?;
    let ridge = active(s, shop, &mut dice, &client("Ridgeview Remodel", "RIDG", "#5f8f8b", HouseStyle::Midcentury, "The Amari family", "77 Ridgeview Court", SAM, &[SAM, LEE], Some(52), false), &EARLY, &["Living room", "Den", "Primary bedroom"])?;
    ridgeview(s, shop, &ridge)?;
    let bay = active(s, shop, &mut dice, &client("Bayside Guest House", "BAY", "#b08a4e", HouseStyle::Beach, "M. Ellison", "5 Bayside Lane", JO, &[JO], Some(88), false), &EARLY, &["Guest suite", "Porch"])?;
    bayside(s, shop, &bay)?;
    let fern = active(s, shop, &mut dice, &client("Fernwood Library", "FERN", "#7d6b5d", HouseStyle::Victorian, "Fernwood Trust", "1 Fernwood Green", SAM, &[SAM], None, false), &LATE, &["Reading room", "Entry", "Children's corner"])?;
    fernwood(s, &fern)
}

/// Signed on paper, first payment in, then one large proposal, paid, and everything on it ordered.
fn active(s: &Seed, shop: &Shop, dice: &mut Dice, client: &Client, stages: &[Stage], rooms: &[&str]) -> Res<Id> {
    let id = project(s, client)?;
    s.c.execute("UPDATE projects SET contract_status = 'signed', contract_signed = ? WHERE id = ?", (Seed::ago(86), &id))?;
    s.first_payment(&id, 84)?;
    let rooms = rooms.iter().map(|name| room(s, &id, name, 0)).collect::<Res<Vec<_>>>()?;
    let mut items: Vec<(&str, Id)> = vec![];
    for n in 0..LINES {
        let (name, color, cost) = PIECES[dice.roll(PIECES.len())];
        let (vendor, count) = (VENDORS[dice.roll(VENDORS.len())], u32::try_from(1 + dice.roll(6)).unwrap_or(1));
        let part = Part { name, vendor: &shop.vendors[vendor], cost, qty: i64::from(count) * 1_000, unit: "ea", com: false, ship_to: "" };
        items.push((vendor, s.item(&id, &rooms[n % rooms.len()], &Thing { name, kind: None, qty: count, color, image: None, markup: 250_000, freight: 0, specs: &[], parts: &[part] })?));
    }
    let all: Vec<Id> = items.iter().map(|(_, id)| id.clone()).collect();
    let proposal = s.propose(&id, &all, "Everything we walked through together, in one place.", 70)?;
    s.sign(&id, &proposal, client.client, 66)?;
    s.pay(&proposal, "Bank transfer", 63)?;
    items.sort_by_key(|(vendor, _)| *vendor);
    for same in items.chunk_by(|a, b| a.0 == b.0).flat_map(|same| same.chunks(3)) {
        let parts = same.iter().map(|(_, item)| s.parts(item)).collect::<Res<Vec<_>>>()?.concat();
        let stage = stages[dice.roll(stages.len())];
        order(s, shop, dice, &id, &parts, stage)?;
    }
    s.c.execute("UPDATE projects SET budget = 216000 WHERE id = ?", [&id])?;
    for (days, time) in [(62, 9_000), (48, 12_600), (31, 7_200), (15, 10_800), (6, 5_400)] {
        s.time(&id, client.lead, ["Sourcing", "Client meeting", "Drawings", "Site visit", "Vendor follow-ups"][dice.roll(5)], days, time, true)?;
    }
    Ok(id)
}

fn order(s: &Seed, shop: &Shop, dice: &mut Dice, project: &Id, parts: &[Id], stage: Stage) -> Res<()> {
    let who = if dice.roll(3) == 0 { SAM } else { JO };
    let ahead = i64::try_from(dice.roll(34)).unwrap_or(0);
    let po = s.order(project, parts, who, if matches!(stage, Stage::Sent) { 1 } else { 55 - ahead / 3 })?;
    if matches!(stage, Stage::Sent) {
        return Ok(());
    }
    let done = matches!(stage, Stage::Received | Stage::Installed);
    s.acknowledge(&po, &format!("{}-{}", ["A", "SO", "C"][dice.roll(3)], 10_000 + dice.roll(80_000)), if done { -10 } else { 9 + ahead.min(8) }, 40)?;
    match stage {
        Stage::Making => s.move_to(parts, &shop.columns["In production"], 20),
        Stage::Backordered => s.move_to(parts, &shop.columns["Backordered"], 8),
        Stage::Shipped => s.ship(&po, "FedEx", &format!("7946{:08}", dice.roll(99_999_999)), 1 + ahead % 9, 3),
        Stage::Workroom => {
            s.ship(&po, "FedEx", &format!("7946{:08}", dice.roll(99_999_999)), 10, 9)?;
            s.move_to(parts, &shop.columns["At workroom"], 2)
        }
        Stage::Received | Stage::Installed => {
            s.receive(parts, false, "", 9)?;
            if matches!(stage, Stage::Installed) { s.move_to(parts, &shop.columns["Installed"], 5) } else { Ok(()) }
        }
        Stage::Sent | Stage::Acknowledged => Ok(()),
    }
}

/// One more item, already cleared to order by hand.
fn extra(s: &Seed, shop: &Shop, project: &Id, thing: (&str, &str, u32), vendor: &str, cost: i64) -> Res<(Id, Vec<Id>)> {
    let (name, color, qty) = thing;
    let room: Id = s.c.query_row("SELECT id FROM rooms WHERE project_id = ? ORDER BY position LIMIT 1", [project], |r| r.get(0))?;
    let part = Part { name, vendor: &shop.vendors[vendor], cost, qty: i64::from(qty) * 1_000, unit: "ea", com: false, ship_to: "" };
    let item = s.item(project, &room, &Thing { name, kind: None, qty, color, image: None, markup: 250_000, freight: 0, specs: &[], parts: &[part] })?;
    let parts = s.parts(&item)?;
    Ok((item, parts))
}
fn cleared(s: &Seed, shop: &Shop, project: &Id, thing: (&str, &str, u32), vendor: &str, cost: i64) -> Res<Vec<Id>> {
    let (item, parts) = extra(s, shop, project, thing, vendor, cost)?;
    crate::model::clear_to_order(s.c, &[item])?;
    Ok(parts)
}

/// Chairs nobody has confirmed, and a chandelier that lands after install day.
fn lakeview(s: &Seed, shop: &Shop, lake: &Id) -> Res<()> {
    let chandelier = cleared(s, shop, lake, ("Linear chandelier, 60 in", "#c7b07b", 1), "bright", 318_000)?;
    let po = s.order(lake, &chandelier, JO, 38)?;
    s.acknowledge(&po, "BR-2107", 12, 36)?;
    s.move_to(&chandelier, &shop.columns["Backordered"], 2)?;
    s.c.execute("UPDATE pos SET eta = ? WHERE id = ?", (s.day(30), &po))?;
    let chairs = cleared(s, shop, lake, ("Teak dining chair", "#a9845c", 6), "coast", 46_000)?;
    let po = s.order(lake, &chairs, JO, 6)?;
    s.task(Some(lake), "Ask the building about elevator hours for install", Some(3), Priority::Normal, Some(LEE), About::Nothing)?;
    s.task(Some(lake), "Check the balcony cushions against the teak finish", Some(5), Priority::Normal, Some(JO), About::Order(&po))
}

fn elm_street(s: &Seed, shop: &Shop, elm: &Id) -> Res<()> {
    let vanity = cleared(s, shop, elm, ("Custom vanity, rift oak", "#b99a70", 1), "cabinet", 465_000)?;
    let po = s.order(elm, &vanity, SAM, 24)?;
    s.acknowledge(&po, "CC-118", 19, 22)?;
    s.move_to(&vanity, &shop.columns["In production"], 10)?;
    let slab = cleared(s, shop, elm, ("Quartz slab, Calacatta", "#ebe8e2", 2), "stone", 187_500)?;
    s.order(elm, &slab, SAM, 1)?;
    s.task(Some(elm), "Send cabinet elevations to the client", Some(-1), Priority::Normal, Some(SAM), About::Nothing)
}

/// A new client, waiting for their contract.
fn oak_lane(s: &Seed) -> Res<()> {
    let oak = project(s, &Client {
        name: "Oak Lane Cottage", code: "OAK", color: "#a46a5a", house: HouseStyle::Cottage, client: "R. Delgado", address: "21 Oak Lane, Hood River, OR 97031", lead: SAM, team: &[SAM, JO], install: None, upfront: 500_000, tax: 0, started: 2, pinned: true,
    })?;
    for name in ["Sunroom", "Living room", "Loft bedroom"] {
        room(s, &oak, name, 0)?;
    }
    s.task(Some(&oak), "Measure the sunroom", Some(5), Priority::Normal, Some(JO), About::Nothing)
}

/// Signed yesterday, so there is something to celebrate and a payment to record.
fn pier_nine(s: &Seed, shop: &Shop, pier: &Id) -> Res<()> {
    let items = [("Modular sofa, sand", "#d1c1a5", 1, "north", 612_000), ("Paper lantern, 30 in", "#f1eadb", 2, "bright", 23_500), ("Ash dining table", "#d3b88c", 1, "harbor", 284_000)]
        .map(|(name, color, qty, vendor, cost)| extra(s, shop, pier, (name, color, qty), vendor, cost).map(|(item, _)| item)).into_iter().collect::<Res<Vec<_>>>()?;
    let id = s.propose(pier, &items, "The main floor, start to finish. The table can seat eight with the leaf in.", 4)?;
    s.sign(pier, &id, "Kei Tanaka", 0)
}

fn ridgeview(s: &Seed, shop: &Shop, ridge: &Id) -> Res<()> {
    let mirror = cleared(s, shop, ridge, ("Antiqued mirror, 40 in", "#b7b3a6", 1), "vale", 88_000)?;
    let po = s.order(ridge, &mirror, SAM, 30)?;
    s.acknowledge(&po, "VC-77", -1, 29)?;
    s.receive(&mirror, true, "Corner is chipped, box was crushed", 1)?;
    let bench = cleared(s, shop, ridge, ("Oak entry bench", "#c09a6b", 1), "harbor", 92_000)?;
    let po = s.order(ridge, &bench, SAM, 41)?;
    s.acknowledge(&po, "HP-4410", -4, 39)
}

fn bayside(s: &Seed, shop: &Shop, bay: &Id) -> Res<()> {
    let items = [("Rattan daybed", "#c49a62", "coast", 176_000), ("Striped outdoor rug, 8 × 10", "#8ea3b0", "field", 64_000)]
        .map(|(name, color, vendor, cost)| extra(s, shop, bay, (name, color, 1), vendor, cost).map(|(item, _)| item)).into_iter().collect::<Res<Vec<_>>>()?;
    let id = s.propose(bay, &items, "Two ideas for the porch.", 3)?;
    let line: Id = s.c.query_row("SELECT id FROM proposal_lines WHERE proposal_id = ? ORDER BY position LIMIT 1", [&id], |r| r.get(0))?;
    signing::decide(s.c, bay, &line, LineDecisionIn { decision: Decision::Declined, comment: Some("I love it, but it's too deep for the porch.".into()) })?;
    s.c.execute("UPDATE proposals SET opened = ? WHERE id = ?", (Seed::ago(1), id))?;
    s.happened(1)
}

/// Nearly finished: more hours than the retainer covered, invoiced and paid.
fn fernwood(s: &Seed, fern: &Id) -> Res<()> {
    s.time(fern, SAM, "Install week", 5, 100_800, true)?;
    let id = invoices::draft(s.c, fern, false)?;
    invoices::send(s.c, &id, s.by(SAM))?;
    s.c.execute("UPDATE invoices SET created = ?1, sent = ?1 WHERE id = ?2", (Seed::ago(4), &id))?;
    s.happened(4)?;
    pay_invoice(s, &id, 0)
}
