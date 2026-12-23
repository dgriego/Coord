//! Hillside Residence: a sofa with a cutting to check, drapery ready to order, a proposal gone quiet,
//! freight over by $45, a lighting schedule with changes nobody has issued, and hours past the retainer.
use super::Named;
use super::seed::{About, JO, LEE, Part, SAM, Seed, Thing};
use super::setup::{Client, Shop, project, room};
use super::swatch::{weave, wood};
use crate::db::new_id;
use crate::error::{Fail, Res};
use crate::routes::{onboarding, portal, receiving, revisions, schedules};
use coord_core::types::*;

const WORKROOM: &str = "Northside Upholstery\n220 Mill Road\nPortland, OR 97210";
const SITE: &str = "Hillside Residence, job site\n12 Hill Road\nPortland, OR 97221";

pub fn build(s: &Seed, shop: &Shop) -> Res<()> {
    let hill = project(s, &Client {
        name: "Hillside Residence", code: "HILL", color: "#7b8b69", house: HouseStyle::Craftsman, client: "The Hollis family", address: "12 Hill Road, Portland, OR 97221", lead: SAM, team: &[SAM, JO, LEE],
        install: Some(45), upfront: 525_000, tax: 82_500, started: 64, pinned: true,
    })?;
    bring_on_board(s, shop, &hill)?;
    let items = items(s, shop, &hill)?;
    let first = s.propose(&hill, &[items["sofa"].clone(), items["lamps"].clone(), items["drapery"].clone()], "The pieces with the longest wait come first, so we can hold your install date.", 34)?;
    s.sign(&hill, &first, "Dana Hollis", 32)?;
    s.pay(&first, "Bank transfer", 30)?;
    orders(s, shop, &hill, &items)?;
    lighting(s, &hill, &items)?;
    let second = ["rug", "bed", "nightstands", "pendants"].map(|k| items[k].clone());
    let second = s.propose(&hill, &second, "Next up: the rug that ties the living room together, and everything for the bedroom.", 9)?;
    s.c.execute("UPDATE proposals SET opened = ? WHERE id = ?", (Seed::ago(3), second))?;
    s.happened(9)?;
    latest(s, &items)?;
    s.c.execute("UPDATE items SET freight_actual = 84500 WHERE id = ?", [&items["sofa"]])?;
    hours(s, &hill)?;
    notes_and_tasks(s, &hill, &items)
}

/// Contract filled in, sent, signed and paid.
fn bring_on_board(s: &Seed, shop: &Shop, hill: &Id) -> Res<()> {
    let c = s.c;
    let field = |label: &str| c.query_row("SELECT f.value ->> 'id' FROM contract_templates t, json_each(t.fields) f WHERE t.id = ? AND f.value ->> 'label' = ?", [shop.contract.as_str(), label], |r| r.get::<_, String>(0));
    let long = |days| coord_paper::show::long_day(&s.day(days));
    let typed = serde_json::json!({ field("Date")?: long(-63), field("Start date")?: long(-58) }).to_string();
    c.execute("UPDATE projects SET contract_template = ?, contract_values = ?, contract_status = 'draft' WHERE id = ?", (&shop.contract, typed, hill))?;
    onboarding::send(c, hill, s.by(SAM))?;
    s.happened(63)?;
    portal::sign_contract(c, hill, "Dana Hollis", None)?;
    c.execute("UPDATE projects SET contract_sent = ?, contract_signed = ? WHERE id = ?", (Seed::ago(63), Seed::ago(61), hill))?;
    s.first_payment(hill, 60)?;
    c.execute("UPDATE projects SET rate = 17500, budget = 216000 WHERE id = ?", [hill])?;
    Ok(())
}

fn items(s: &Seed, shop: &Shop, hill: &Id) -> Res<Named> {
    let living = room(s, hill, "Living room", 1_800_000)?;
    let bedroom = room(s, hill, "Primary bedroom", 950_000)?;
    let kitchen = room(s, hill, "Kitchen", 900_000)?;
    let bath = room(s, hill, "Primary bath", 600_000)?;
    let (v, t) = (&shop.vendors, &shop.types);
    let cloth = |name: &str, hex: &str| s.file(name, "image/png", &weave(hex)?).map(Some);
    let grain = |name: &str, hex: &str| s.file(name, "image/png", &wood(hex)?).map(Some);
    let one = |name, vendor, cost, qty| [Part { name, vendor, cost, qty, unit: "ea", com: false, ship_to: "" }];
    let things = [
        ("sofa", &living, Thing { name: "Tight-back sofa, 96 in", kind: Some(&t["Upholstered seating"]), qty: 1, color: "#7b8b69", image: cloth("Wren linen, Moss.png", "#7b8b69")?, markup: 250_000, freight: 80_000,
            specs: &[("Frame style", "Tight back, track arm"), ("Seat height", "18 in"), ("Cushion fill", "Down-wrapped foam"), ("Welt detail", "Self welt"), ("Leg finish", "Walnut, oil")],
            parts: &[Part { name: "Frame and upholstery labor", vendor: &v["north"], cost: 541_000, qty: 1_000, unit: "ea", com: false, ship_to: "" }, Part { name: "Wren linen, Moss", vendor: &v["linen"], cost: 18_500, qty: 14_000, unit: "yd", com: true, ship_to: WORKROOM }] }),
        ("lamps", &living, Thing { name: "Ceramic table lamp, oat glaze", kind: Some(&t["Table lamp"]), qty: 2, color: "#d8cbb3", image: None, markup: 300_000, freight: 0,
            specs: &[("Lamping", "E26 LED 2700K"), ("Finish", "Oat glaze, brass"), ("Dimmable", "Yes, 3-way"), ("Shade", "Linen drum"), ("Switch", "3-way socket")], parts: &one("Table lamp", &v["bright"], 41_000, 2_000) }),
        ("rug", &living, Thing { name: "Hand-knotted wool rug, 9 × 12", kind: Some(&t["Rug"]), qty: 1, color: "#a89a86", image: cloth("Hand-knotted wool.png", "#a89a86")?, markup: 250_000, freight: 22_000,
            specs: &[("Size", "9 × 12 ft"), ("Material", "Hand-knotted wool"), ("Pile height", "0.4 in"), ("Rug pad", "Felt and rubber")], parts: &one("Rug", &v["field"], 285_000, 1_000) }),
        ("coffee", &living, Thing { name: "Travertine coffee table", kind: Some(&t["Case goods"]), qty: 1, color: "#e3d5bd", image: None, markup: 250_000, freight: 0,
            specs: &[("Dimensions", "54 × 30 × 15 in"), ("Wood", ""), ("Finish", "Honed, unfilled")], parts: &one("Coffee table", &v["stone"], 198_000, 1_000) }),
        ("drapery", &bedroom, Thing { name: "Pinch-pleat drapery, pair", kind: Some(&t["Drapery"]), qty: 1, color: "#9fb0c4", image: cloth("Harbor sheer, Mist.png", "#9fb0c4")?, markup: 350_000, freight: 12_000,
            specs: &[("Mount", "Ceiling"), ("Finished width", "2 × 60 in"), ("Finished length", "96 in"), ("Control", "Hand-drawn wand"), ("Header style", "Pinch pleat"), ("Lining", "Blackout"), ("Hardware", "Ceiling track"), ("Fullness", "2.5×")],
            parts: &[Part { name: "Harbor sheer, Mist", vendor: &v["linen"], cost: 6_445, qty: 22_500, unit: "yd", com: true, ship_to: "Stitchline Workroom\n91 Foundry Lane\nPortland, OR 97214" }, Part { name: "Fabrication and lining", vendor: &v["stitch"], cost: 118_000, qty: 1_000, unit: "ea", com: false, ship_to: SITE }] }),
        ("bed", &bedroom, Thing { name: "Channel-back queen bed", kind: Some(&t["Upholstered seating"]), qty: 1, color: "#c2b7a4", image: cloth("Oatmeal boucle.png", "#c2b7a4")?, markup: 350_000, freight: 45_000,
            specs: &[("Frame style", "Channel back"), ("Welt detail", "None"), ("Leg finish", "Hidden plinth")], parts: &one("Bed", &v["harbor"], 320_000, 1_000) }),
        ("nightstands", &bedroom, Thing { name: "Walnut nightstand", kind: Some(&t["Case goods"]), qty: 2, color: "#7a5a3f", image: grain("Black walnut, oiled.png", "#7a5a3f")?, markup: 280_000, freight: 0,
            specs: &[("Dimensions", "24 × 18 × 26 in"), ("Wood", "Black walnut"), ("Finish", "Oil")], parts: &one("Nightstand", &v["harbor"], 78_000, 2_000) }),
        ("pendants", &kitchen, Thing { name: "Blown-glass pendant, smoke", kind: Some(&t["Pendant"]), qty: 3, color: "#6f6a66", image: None, markup: 300_000, freight: 9_000,
            specs: &[("Lamping", "E26 LED 2700K"), ("Finish", "Smoke glass"), ("Dimmable", "Yes"), ("Mounting height", "30 in above island"), ("Canopy finish", "Black")], parts: &one("Pendant", &v["bright"], 36_500, 3_000) }),
        ("stools", &kitchen, Thing { name: "Leather counter stool", kind: Some(&t["Upholstered seating"]), qty: 3, color: "#8b5e3c", image: None, markup: 250_000, freight: 0,
            specs: &[("Frame style", "Sling"), ("Seat height", "26 in"), ("Leg finish", "Blackened steel")], parts: &one("Counter stool", &v["harbor"], 64_000, 3_000) }),
        ("sconces", &bath, Thing { name: "Vanity sconce, aged brass", kind: Some(&t["Sconce"]), qty: 2, color: "#b8955a", image: None, markup: 300_000, freight: 0,
            specs: &[("Lamping", "G9 LED 3000K"), ("Finish", "Aged brass"), ("Dimmable", "Yes"), ("Center height", "66 in"), ("Backplate size", "5 in round")], parts: &one("Sconce", &v["bright"], 29_800, 2_000) }),
        ("tile", &bath, Thing { name: "Zellige wall tile, chalk", kind: None, qty: 1, color: "#ece7dc", image: None, markup: 200_000, freight: 0, specs: &[],
            parts: &[Part { name: "Tile, 4 × 4 in", vendor: &v["oakwell"], cost: 2_400, qty: 85_000, unit: "sq ft", com: false, ship_to: SITE }] }),
    ];
    things.into_iter().map(|(key, room, thing)| Ok((key, s.item(hill, room, &thing)?))).collect()
}

/// Two orders for the sofa and one for the lamps. The drapery is paid for and still waits.
fn orders(s: &Seed, shop: &Shop, hill: &Id, items: &Named) -> Res<()> {
    let sofa = s.parts(&items["sofa"])?;
    let frame = s.order(hill, &sofa[..1], SAM, 28)?;
    let fabric = s.order(hill, &sofa[1..], SAM, 28)?;
    let lamps = s.order(hill, &s.parts(&items["lamps"])?, SAM, 28)?;
    s.acknowledge(&frame, "NU-55120", 29, 27)?;
    s.acknowledge(&fabric, "LL-88213", 7, 27)?;
    s.acknowledge(&lamps, "BR-2041", 3, 26)?;
    s.move_to(&sofa[..1], &shop.columns["In production"], 12)?;
    s.ship(&lamps, "UPS", "1Z999AA10123456784", 3, 4)?;
    let memo = s.file("Memo, Wren linen, Moss.png", "image/png", &weave("#7b8b69")?)?;
    s.c.execute("UPDATE components SET memo_file = ? WHERE id = ?", (memo, &sofa[1]))?;
    Ok(())
}

/// What came in since the second proposal went out.
fn latest(s: &Seed, items: &Named) -> Res<()> {
    let fabric = s.parts(&items["sofa"])?.pop().ok_or_else(|| Fail::internal("demo", "no fabric"))?;
    let cutting = s.file("Cutting, lot 24-118.png", "image/png", &weave("#76875f")?)?;
    receiving::add_cutting(s.c, &fabric, &cutting, "24-118", crate::model::By::Outside("Linen & Loom"))?;
    s.happened(1)
}

fn lighting(s: &Seed, hill: &Id, items: &Named) -> Res<()> {
    let c = s.c;
    let id = schedules::create(c, hill, &ScheduleIn { name: "Lighting".into(), prefix: "L".into() })?;
    let row = |item: Option<&str>, name: Option<&str>, location: &str, qty, finish: &str, spec: &str| ScheduleRowIn {
        item_id: item.map(|i| items[i].clone()), tag: None, name: name.map(Into::into), location: Some(location.into()), qty: Some(qty), finish: Some(finish.into()), spec: Some(spec.into()), notes: None,
    };
    schedules::add_row(c, &id, row(Some("pendants"), None, "Over island", 3, "Smoke glass, black canopy", "E26 LED 2700K"))?;
    let downlights = schedules::add_row(c, &id, row(None, Some("Recessed downlight, 3 in trimless"), "Kitchen ceiling", 10, "Flush white", "Integrated LED 2700K"))?;
    schedules::add_row(c, &id, row(None, Some("Under-cabinet LED tape"), "Under uppers", 4, "Aluminum channel", "2700K, 24V"))?;
    revisions::issue(c, &id, &IssueIn { note: "First issue for electrical pricing".into(), reasons: vec![] }, &s.people[JO], s.by(JO))?;
    c.execute("UPDATE revisions SET issued = ?", [Seed::ago(14)])?;
    s.happened(14)?;
    c.execute("UPDATE schedule_rows SET qty = 12 WHERE id = ?", [downlights])?;
    schedules::add_row(c, &id, row(Some("sconces"), None, "Either side of mirror", 2, "Aged brass", "G9 LED 3000K")).map(|_| ())
}

fn hours(s: &Seed, hill: &Id) -> Res<()> {
    let entries = [
        (SAM, "Concept presentation prep", 56, 16_200, true), (JO, "Site measure", 54, 10_320, true), (SAM, "Sourcing, living room", 52, 21_600, true), (JO, "Drawings, primary bedroom", 44, 26_100, true),
        (JO, "Internal team sync", 43, 3_600, false), (SAM, "Client meeting", 36, 7_200, true), (SAM, "Proposal 2 prep", 13, 20_400, true), (JO, "Vendor follow-ups", 11, 10_800, true),
        (SAM, "Shop drawing review, sofa", 10, 12_600, true), (JO, "Lighting schedule changes", 2, 5_400, true),
    ];
    entries.into_iter().try_for_each(|(who, task, days, time, bill)| s.time(hill, who, task, days, time, bill))
}

fn notes_and_tasks(s: &Seed, hill: &Id, items: &Named) -> Res<()> {
    let notes = [
        (SAM, "Client loves warm metals. No chrome or polished nickel anywhere.", 60), (JO, "The install crew is free that whole week. Book the service elevator 48 hours ahead.", 12),
        (SAM, "The sofa's memo is in the Hillside bin, shelf 3. Compare every cutting to it.", 10),
    ];
    for (who, text, days) in notes {
        s.c.execute("INSERT INTO notes (id, project_id, text, by, at) VALUES (?, ?, ?, ?, ?)", (new_id(), hill, text, &s.people[who], Seed::ago(days)))?;
    }
    let task = |name, due, priority, who, item: Option<&str>| s.task(Some(hill), name, due, priority, who, item.map_or(About::Nothing, |i| About::Item(&items[i])));
    task("Confirm drapery stack-back with the installer", Some(1), Priority::High, Some(SAM), Some("drapery"))?;
    task("Send lighting schedule revision 2 to the contractor", Some(0), Priority::Normal, Some(JO), None)?;
    task("Finalize the bath tile", Some(7), Priority::Normal, Some(SAM), Some("tile"))?;
    task("Get a freight quote for the rug", Some(8), Priority::Normal, Some(JO), Some("rug"))?;
    task("Order brass finish samples", None, Priority::Low, None, Some("pendants"))?;
    task("Review sofa shop drawing markup", Some(-10), Priority::Normal, Some(SAM), Some("sofa"))?;
    s.c.execute("UPDATE tasks SET done = ?, done_by = assignee WHERE name = 'Review sofa shop drawing markup'", [Seed::ago(10)])?;
    Ok(())
}
