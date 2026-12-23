//! The heart of Coord: an item, what it costs, what the client pays and how far along it is.
//! Every screen and document that shows an item reads it through `items`.
use crate::db::{list, now};
use crate::error::{Fail, Res};
use coord_core::money::{MAX_CENTS, mark_up, times};
use coord_core::types::*;
use rusqlite::{Connection, Row, named_params, types::Type};
use std::collections::HashMap;
use std::str::FromStr;

/// Reads a stored word back into its enum.
pub fn word<T: FromStr<Err = String>>(r: &Row, col: &str) -> rusqlite::Result<T> {
    let s: String = r.get(col)?;
    s.parse().map_err(|e: String| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, e.into()))
}
pub fn maybe_word<T: FromStr<Err = String>>(r: &Row, col: &str) -> rusqlite::Result<Option<T>> {
    let s: Option<String> = r.get(col)?;
    s.map(|s| s.parse()).transpose().map_err(|e: String| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, e.into()))
}

/// Who is looking. Costs leave the server only for people who may see them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View { WithCosts, NoCosts }
impl View {
    pub fn of(sees_costs: bool) -> Self {
        if sees_costs { Self::WithCosts } else { Self::NoCosts }
    }
}

pub enum Pick<'a> { Project(&'a Id), Ids(&'a [Id]) }

/// Two queries, however many items.
pub fn items(c: &Connection, pick: Pick, view: View) -> Res<Vec<Item>> {
    let (project, ids) = match pick {
        Pick::Project(p) => (Some(p), list(&[])),
        Pick::Ids(ids) => (None, list(ids)),
    };
    let filter = if project.is_some() { "i.project_id = :project AND :ids IS NOT 0" } else { "i.id IN rarray(:ids) AND :project IS NULL" };
    let params = named_params! { ":project": project, ":ids": ids };
    let mut parts: HashMap<Id, Vec<Part>> = HashMap::new();
    let mut q = c.prepare_cached(&format!(
        "SELECT k.*, v.name AS vendor_name, CASE p.status WHEN 'draft' THEN 'Draft' ELSE p.code END AS po_code, p.status AS po_status, b.stage,
           COALESCE((SELECT MAX(s.eta) FROM shipments s WHERE s.po_id = k.po_id AND s.eta IS NOT NULL), p.eta) AS eta
         FROM components k JOIN items i ON i.id = k.item_id
         LEFT JOIN vendors v ON v.id = k.vendor_id LEFT JOIN pos p ON p.id = k.po_id
         LEFT JOIN board_columns b ON b.id = k.column_id
         WHERE {filter} ORDER BY k.item_id, k.position"
    ))?;
    for part in q.query_map(params, part)? {
        let (item, part) = part?;
        parts.entry(item).or_default().push(part);
    }
    let mut q = c.prepare_cached(&format!(
        "SELECT i.*, t.name AS type_name, g.name AS type_group FROM items i JOIN rooms r ON r.id = i.room_id
         LEFT JOIN item_types t ON t.id = i.type_id LEFT JOIN item_types g ON g.id = t.parent_id WHERE {filter} ORDER BY r.position, i.position, i.created"
    ))?;
    let rows = q.query_map(params, |r| {
        let id: Id = r.get("id")?;
        item(r, parts.remove(&id).unwrap_or_default(), view)
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn one_item(c: &Connection, id: &Id, view: View) -> Res<Item> {
    let item = items(c, Pick::Ids(std::slice::from_ref(id)), view)?.pop().ok_or_else(Fail::not_found)?;
    // Every save ends here, so an item past the money policy's limit is undone before it's kept.
    let most = item.costs.as_ref().map_or(item.price, |c| c.cost.max(item.price));
    if most.0 > MAX_CENTS { Err(Fail::field("unit_cost", "This adds up to more than a billion dollars. Check the cost and the quantity.")) } else { Ok(item) }
}

/// Stops at the largest number instead of wrapping around to a small one.
fn sum(amounts: impl Iterator<Item = Cents>) -> Cents {
    Cents(amounts.fold(0, |all, one| all.saturating_add(one.0)))
}

/// A component with its cost still on it. Private, so a cost can't leave this file by accident.
struct Part { c: Component, cost: Cents, damaged: bool }

fn part(r: &Row) -> rusqlite::Result<(Id, Part)> {
    let po_status: Option<PoStatus> = maybe_word(r, "po_status")?;
    let c = Component {
        id: r.get("id")?, name: r.get("name")?, vendor_id: r.get("vendor_id")?, vendor_name: r.get("vendor_name")?,
        qty: Milli(r.get("qty")?), unit: r.get("unit")?, unit_cost: None, com: r.get("com")?, ship_to: r.get("ship_to")?,
        po_id: r.get("po_id")?, po_code: r.get("po_code")?, column_id: r.get("column_id")?, stage: maybe_word(r, "stage")?,
        eta: r.get("eta")?, cfa: word(r, "cfa")?, cfa_lot: r.get("cfa_lot")?, memo_file: r.get("memo_file")?, cutting_file: r.get("cutting_file")?, receive_photo: r.get("receive_photo")?,
        locked: po_status.is_some_and(|s| s != PoStatus::Draft),
    };
    Ok((r.get("item_id")?, Part { c, cost: Cents(r.get("unit_cost")?), damaged: r.get("damaged")? }))
}

fn item(r: &Row, parts: Vec<Part>, view: View) -> rusqlite::Result<Item> {
    let markup: Option<i64> = r.get("markup")?;
    let pricing = match markup {
        Some(m) => Pricing::Markup { markup: Ppm(m) },
        None => Pricing::Fixed { price: Cents(r.get("fixed_price")?) },
    };
    let cost = sum(parts.iter().map(|p| times(p.cost, p.c.qty)));
    let agreed: Option<i64> = r.get("agreed_price")?;
    let price = match pricing {
        _ if agreed.is_some() => Cents(agreed.unwrap_or_default()),
        Pricing::Markup { markup } => sum(parts.iter().map(|p| times(mark_up(p.cost, markup), p.c.qty))),
        Pricing::Fixed { price } => price,
    };
    let client: ClientState = word(r, "client")?;
    let cleared: Option<i64> = r.get("cleared")?;
    let flag = flag(&parts);
    let journey = journey(client, cleared.is_some(), parts.iter().map(|p| p.c.stage));
    let show = view == View::WithCosts;
    let components = parts.into_iter().map(|p| Component { unit_cost: show.then_some(p.cost), ..p.c }).collect();
    let specs: String = r.get("specs")?;
    let name: String = r.get("name")?;
    Ok(Item {
        schedule: belongs_on(r, &name)?,
        id: r.get("id")?, project_id: r.get("project_id")?, room_id: r.get("room_id")?, name, type_id: r.get("type_id")?,
        qty: r.get("qty")?, color: r.get("color")?, image: r.get("image")?, source_url: r.get("source_url")?, notes: r.get("notes")?,
        specs: serde_json::from_str(&specs).unwrap_or_default(), components,
        costs: show.then_some(CostView { cost, margin: price - cost, pricing }), price, agreed: agreed.is_some(),
        freight: Cents(r.get("freight")?), freight_actual: r.get::<_, Option<i64>>("freight_actual")?.map(Cents), freight_decision: maybe_word(r, "freight_decision")?,
        client, client_note: r.get("client_note")?, journey, flag, position: r.get("position")?,
    })
}

/// The studio's own pick, then what its type says, then its name.
fn belongs_on(r: &Row, name: &str) -> rusqlite::Result<Option<ScheduleKind>> {
    let (kind, group): (Option<String>, Option<String>) = (r.get("type_name")?, r.get("type_group")?);
    Ok(maybe_word(r, "schedule")?.or_else(|| [kind.as_deref(), group.as_deref(), Some(name)].into_iter().flatten().find_map(ScheduleKind::of)))
}

fn flag(parts: &[Part]) -> Option<String> {
    let found = parts.iter().find_map(|p| match p.c.cfa {
        _ if p.damaged => Some("Damaged"),
        CfaStatus::Review => Some("Cutting to approve"),
        _ => None,
    });
    found.map(Into::into)
}

/// An item is only as far along as its slowest component.
pub fn journey(client: ClientState, cleared: bool, stages: impl Iterator<Item = Option<OrderStage>>) -> Journey {
    let slowest = stages.map(|s| s.unwrap_or(OrderStage::ToOrder)).min().unwrap_or(OrderStage::ToOrder);
    match slowest {
        OrderStage::Sent => Journey::Ordered,
        OrderStage::Acknowledged => Journey::Acknowledged,
        OrderStage::Making => Journey::Making,
        OrderStage::Shipped => Journey::Shipped,
        OrderStage::Received => Journey::Received,
        OrderStage::Installed => Journey::Installed,
        OrderStage::ToOrder if cleared => Journey::Paid,
        OrderStage::ToOrder => match client {
            ClientState::None | ClientState::Declined => Journey::Specified,
            ClientState::Proposed => Journey::Proposed,
            ClientState::Approved => Journey::Approved,
            ClientState::Paid => Journey::Paid,
        },
    }
}

/// The built-in column for a stage.
pub fn column_for(c: &Connection, stage: OrderStage) -> Res<Id> {
    Ok(c.prepare_cached("SELECT id FROM board_columns WHERE stage = ? AND builtin ORDER BY position LIMIT 1")?.query_row([stage.as_str()], |r| r.get(0))?)
}

/// The client has paid, or the studio says go: its components join the board under "To order".
pub fn clear_to_order(c: &Connection, item_ids: &[Id]) -> Res<()> {
    let ids = list(item_ids);
    c.prepare_cached("UPDATE items SET cleared = COALESCE(cleared, ?) WHERE id IN rarray(?)")?.execute((now().0, &ids))?;
    c.prepare_cached("UPDATE components SET column_id = ? WHERE column_id IS NULL AND item_id IN rarray(?)")?.execute((column_for(c, OrderStage::ToOrder)?, &ids))?;
    Ok(())
}

/// Moves components on when something happened to them. Never moves one back, so a vendor's late
/// acknowledgment can't undo a receipt, and a custom column at the same stage is left alone.
pub fn advance(c: &Connection, component_ids: &[Id], stage: OrderStage) -> Res<()> {
    let to = column_for(c, stage)?;
    let mut read = c.prepare_cached("SELECT k.id, b.stage FROM components k LEFT JOIN board_columns b ON b.id = k.column_id WHERE k.id IN rarray(?)")?;
    let behind = read.query_map([list(component_ids)], |r| Ok((r.get::<_, Id>("id")?, maybe_word::<OrderStage>(r, "stage")?)))?
        .filter_map(|r| match r { Ok((id, at)) => at.is_none_or(|at| at < stage).then_some(Ok(id)), Err(e) => Some(Err(e)) })
        .collect::<Result<Vec<_>, _>>()?;
    c.prepare_cached("UPDATE components SET column_id = ? WHERE id IN rarray(?)")?.execute((to, list(&behind)))?;
    Ok(())
}

/// Who did something, for the project's activity.
pub enum By<'a> { Person(&'a str, &'a str), Outside(&'a str) }

/// `text` finishes the sentence that starts with the name: "sent HILL-02 to Linen & Loom".
/// `good` news also shows in the Daybook.
pub fn log(c: &Connection, project: Option<&Id>, by: By, text: &str, target: Option<String>, good: bool) -> Res<()> {
    let (person, who) = match by { By::Person(id, name) => (Some(id), name), By::Outside(name) => (None, name) };
    c.prepare_cached("INSERT INTO activity (project_id, at, person, who, text, target, good) VALUES (?, ?, ?, ?, ?, ?, ?)")?
        .execute((project, now().0, person, who, text, target, good))?;
    Ok(())
}

pub fn activity(c: &Connection, column: ActivityOf, id: &str, limit: u32) -> Res<Vec<Activity>> {
    let sql = match column {
        ActivityOf::Project => "SELECT * FROM activity WHERE project_id = ? ORDER BY n DESC LIMIT ?",
        ActivityOf::Target => "SELECT * FROM activity WHERE target = ? ORDER BY n DESC LIMIT ?",
    };
    let mut q = c.prepare_cached(sql)?;
    let rows = q.query_map((id, limit), |r| {
        Ok(Activity { at: At(r.get("at")?), person: r.get("person")?, who: r.get("who")?, text: r.get("text")?, target: r.get("target")? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
pub enum ActivityOf { Project, Target }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_is_as_far_along_as_its_slowest_part() {
        let j = |s: &[Option<OrderStage>]| journey(ClientState::Paid, true, s.iter().copied());
        assert_eq!(j(&[Some(OrderStage::Shipped), Some(OrderStage::Acknowledged)]), Journey::Acknowledged);
        assert_eq!(j(&[Some(OrderStage::Received), None]), Journey::Paid);
        assert_eq!(j(&[]), Journey::Paid);
        assert_eq!(journey(ClientState::Declined, false, [None].into_iter()), Journey::Specified);
    }
}
