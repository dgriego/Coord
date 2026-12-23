//! The studio itself: people, settings, vendors, item types, its contract and its columns.
use super::Named;
use super::seed::{About, JO, LEE, NAMES, SAM, Seed};
use crate::db::new_id;
use crate::error::{Fail, Res};
use crate::routes::auth::add_person;
use coord_core::types::*;

pub struct Shop { pub vendors: Named, pub types: Named, pub columns: Named, pub contract: Id }

const VENDORS: [(&str, &str, &str, &str); 12] = [
    ("north", "Northside Upholstery", "orders@northside.example.com", "RP-1180"), ("linen", "Linen & Loom", "trade@linenloom.example.com", "44127"),
    ("bright", "Bright Room Lighting", "hello@brightroom.example.com", "BR-0932"), ("field", "Fieldstone Rugs", "trade@fieldstone.example.com", "F-2207"),
    ("harbor", "Harbor & Pine", "orders@harborpine.example.com", "HP-515"), ("stitch", "Stitchline Workroom", "work@stitchline.example.com", ""),
    ("coast", "Coastline Outdoor", "sales@coastline.example.com", "7710"), ("stone", "Stone & Slab Co.", "yard@stoneslab.example.com", ""),
    ("cabinet", "Cabinet Craft", "shop@cabinetcraft.example.com", "RP-22"), ("oakwell", "Oakwell Tile", "orders@oakwell.example.com", "OW-318"),
    ("marlow", "Marlow Hardware", "trade@marlow.example.com", "M-9921"), ("vale", "Vale Ceramics", "studio@valeceramics.example.com", ""),
];

/// Name, its parent, and the fields it asks for.
const TYPES: [(&str, Option<&str>, &[&str]); 11] = [
    ("Upholstered seating", None, &["Frame style", "Seat height", "Cushion fill", "Welt detail", "Leg finish"]),
    ("Lighting", None, &["Lamping", "Finish", "Dimmable"]),
    ("Pendant", Some("Lighting"), &["Mounting height", "Drop length", "Canopy finish"]),
    ("Sconce", Some("Lighting"), &["Center height", "Backplate size"]),
    ("Table lamp", Some("Lighting"), &["Shade", "Switch"]),
    ("Window coverings", None, &["Mount", "Finished width", "Finished length", "Control"]),
    ("Drapery", Some("Window coverings"), &["Header style", "Lining", "Hardware", "Fullness"]),
    ("Roman shades", Some("Window coverings"), &["Fold style", "Lining", "Stack height"]),
    ("Shutters", Some("Window coverings"), &["Louver size", "Material", "Frame style"]),
    ("Rug", None, &["Size", "Material", "Pile height", "Rug pad"]),
    ("Case goods", None, &["Dimensions", "Wood", "Finish"]),
];

pub fn studio(s: &Seed) -> Res<Shop> {
    let c = s.c;
    for (who, title, owner, sees) in [(SAM, "Owner, lead designer", true, true), (JO, "Designer", false, true), (LEE, "Assistant", false, false)] {
        add_person(c, &s.people[who], NAMES[who], title, owner, sees)?;
    }
    c.execute(
        "UPDATE studio SET address = ?, ship_to = ?, upfront_name = 'Retainer', upfront_default = 450000, rate = 15000, tax = 0, pay_instructions = ?, invoice_seq = 40",
        ("418 Alder Street, Studio 2\nPortland, OR 97205", "Rivera & Park, c/o Westside Receiving\n2200 NW Industrial Way, Dock 4\nPortland, OR 97210", "Checks to Rivera & Park, 418 Alder Street, Studio 2, Portland, OR 97205.\nFor a bank transfer, call the studio and we'll read you the account number."),
    )?;
    Ok(Shop { vendors: vendors(s)?, types: types(s)?, columns: columns(s)?, contract: contract(s)? })
}

fn vendors(s: &Seed) -> Res<Named> {
    VENDORS.iter().map(|(key, name, email, account)| {
        let id = new_id();
        s.c.execute("INSERT INTO vendors (id, name, email, account) VALUES (?, ?, ?, ?)", (&id, name, email, account))?;
        Ok((*key, id))
    }).collect()
}

fn types(s: &Seed) -> Res<Named> {
    let mut out = Named::new();
    for (name, parent, fields) in TYPES {
        let id = new_id();
        let fields = serde_json::to_string(fields).map_err(|_| Fail::internal("demo", "types"))?;
        s.c.execute("INSERT INTO item_types (id, parent_id, name, fields) VALUES (?, ?, ?, ?)", (&id, parent.and_then(|p| out.get(p)), name, fields))?;
        out.insert(name, id);
    }
    Ok(out)
}

/// Two columns of the studio's own, beside the built-in ones they belong to.
fn columns(s: &Seed) -> Res<Named> {
    for (name, color, stage, position) in [("Backordered", "#c2362b", OrderStage::Acknowledged, 25), ("At workroom", "#7d93ad", OrderStage::Shipped, 45)] {
        s.c.execute("INSERT INTO board_columns (id, name, color, stage, position) VALUES (?, ?, ?, ?, ?)", (new_id(), name, color, stage.as_str(), position))?;
    }
    ["Backordered", "At workroom", "In production", "Installed"].into_iter().map(|name| Ok((name, s.c.query_row("SELECT id FROM board_columns WHERE name = ?", [name], |r| r.get(0))?))).collect()
}

fn contract(s: &Seed) -> Res<Id> {
    let (pdf, fields) = coord_paper::sample_contract("Rivera & Park").map_err(|e| Fail::internal("demo", e))?;
    let file = s.file("Design agreement.pdf", "application/pdf", &pdf)?;
    let id = new_id();
    let fields = serde_json::to_string(&fields).map_err(|_| Fail::internal("demo", "contract"))?;
    s.c.execute("INSERT INTO contract_templates (id, name, file, fields) VALUES (?, 'Design agreement', ?, ?)", (&id, file, fields))?;
    Ok(id)
}

pub struct Client<'a> { pub name: &'a str, pub code: &'a str, pub color: &'a str, pub house: HouseStyle, pub client: &'a str, pub address: &'a str, pub lead: usize, pub team: &'a [usize], pub install: Option<i64>, pub upfront: i64, pub tax: i64, pub started: i64, pub pinned: bool }

/// A pending project, the way every project begins.
pub fn project(s: &Seed, p: &Client) -> Res<Id> {
    let id = new_id();
    s.c.execute(
        "INSERT INTO projects (id, name, code, color, house, client_name, client_email, address, lead, tax, install_date, created, upfront) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (&id, p.name, p.code, p.color, p.house.as_str(), p.client, "client@example.com", p.address, &s.people[p.lead], p.tax, p.install.map(|d| s.day(d)), Seed::ago(p.started), p.upfront),
    )?;
    for who in p.team {
        s.c.execute("INSERT INTO project_team (project_id, person_id) VALUES (?, ?)", (&id, &s.people[*who]))?;
    }
    if p.pinned {
        for person in s.people {
            s.c.execute("INSERT INTO pins (person_id, project_id) VALUES (?, ?)", (person, &id))?;
        }
    }
    Ok(id)
}

pub fn room(s: &Seed, project: &Id, name: &str, budget: i64) -> Res<Id> {
    let id = new_id();
    s.c.execute("INSERT INTO rooms (id, project_id, name, budget, position) SELECT ?1, ?2, ?3, ?4, COUNT(*) FROM rooms WHERE project_id = ?2", (&id, project, name, budget))?;
    Ok(id)
}

pub fn studio_tasks(s: &Seed) -> Res<()> {
    s.task(None, "Renew the Fieldstone trade account", Some(1), Priority::High, Some(SAM), About::Nothing)?;
    s.task(None, "Update the website portfolio", Some(14), Priority::Normal, Some(LEE), About::Nothing)?;
    s.task(None, "File the quarterly sales tax return", Some(24), Priority::Normal, Some(SAM), About::Nothing)?;
    s.task(None, "Reorganize the sample library", None, Priority::Low, None, About::Nothing)
}
