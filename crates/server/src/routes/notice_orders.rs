//! Cards about things that are ordered: cuttings, breakage, dates that slipped, vendors gone quiet.
use crate::error::Res;
use crate::model::View;
use crate::routes::flags::ETA;
use crate::routes::notice::{Look, days, rank, read_day, short, things};
use coord_core::types::*;
use coord_paper::show::{join, qty};
use jiff::civil::Date;

/// What lands soon, each with the project it belongs to.
pub type Arrivals = Vec<(Id, DaybookRow)>;

/// Everything still coming on one purchase order.
struct Coming { po: Id, code: String, project: Id, vendor: String, status: String, sent: At, eta: Option<Date>, component: Id, item: Id, color: String, names: Vec<String> }

impl Coming {
    fn things(&self) -> String {
        things(&self.names.iter().map(String::as_str).collect::<Vec<_>>())
    }
    /// "Linear chandelier", or "3 things on LAKE-09".
    fn what(&self) -> String {
        if self.names.len() == 1 { short(&self.names[0]).into() } else { format!("{} things on {}", self.names.len(), self.code) }
    }
}

/// One query, one entry for each order. Fabric on its way to a workroom goes by its own name:
/// it's the linen that lands on Friday, not the sofa.
fn coming(look: &Look) -> Res<Vec<Coming>> {
    let rows = look.each(
        &format!(
            "SELECT k.id AS component, i.id AS item, CASE k.com WHEN 1 THEN k.name ELSE i.name END AS what, i.color, p.id AS po, p.code, p.project_id, p.status, p.sent, v.name AS vendor, {ETA} AS eta
             FROM board_columns b JOIN components k ON k.column_id = b.id JOIN items i ON i.id = k.item_id JOIN pos p ON p.id = k.po_id JOIN vendors v ON v.id = p.vendor_id
             WHERE b.stage IN ('sent', 'acknowledged', 'making', 'shipped') AND p.sent IS NOT NULL"
        ),
        "p.project_id", "ORDER BY p.rowid, k.item_id, k.position",
        |r| {
            Ok(Coming {
                po: r.get("po")?, code: r.get("code")?, project: r.get("project_id")?, vendor: r.get("vendor")?, status: r.get("status")?, sent: At(r.get("sent")?), eta: read_day(r, "eta")?,
                component: r.get("component")?, item: r.get("item")?, color: r.get("color")?, names: vec![r.get("what")?],
            })
        },
    )?;
    let mut out: Vec<Coming> = vec![];
    for row in rows {
        match out.last_mut().filter(|o| o.po == row.po) {
            Some(order) => {
                if !order.names.contains(&row.names[0]) {
                    order.names.extend(row.names);
                }
            }
            None => out.push(row),
        }
    }
    Ok(out)
}

/// Orders worth a call, and what arrives in the next seven days.
pub fn cards(look: &Look) -> Res<(Vec<Card>, Arrivals)> {
    let coming = coming(look)?;
    let mut out: Vec<Card> = coming.iter().filter_map(|o| misses_install(look, o).or_else(|| late(look, o)).or_else(|| no_ack(look, o)).map(|card| on(o, card))).collect();
    out.extend(cuttings_and_damage(look)?);
    if look.view == View::WithCosts {
        out.extend(ready(look)?);
    }
    Ok((out, arriving(look, &coming)))
}

fn on(o: &Coming, card: Card) -> Card {
    Card { po_id: Some(o.po.clone()), component_id: Some(o.component.clone()), item_id: Some(o.item.clone()), color: Some(o.color.clone()), ..card }
}

fn misses_install(look: &Look, o: &Coming) -> Option<Card> {
    let install = look.places.get(&o.project)?.install.filter(|d| *d >= look.today)?;
    let eta = o.eta.filter(|e| *e > install)?;
    let left = look.days_until(install);
    let after = days(i64::from((eta - install).get_days()));
    let detail = format!("{} says {}, and install day is {}. That's {after} too late. Ask for it sooner, or line up a stand-in.", o.vendor, look.when(eta), look.when(install));
    look.card(CardKind::MissesInstall, &o.po, &o.project, if left <= 14 { rank(10, left) } else { rank(21, left) }, format!("{} will miss install day", o.what()), detail)
}

fn late(look: &Look, o: &Coming) -> Option<Card> {
    let eta = o.eta.filter(|e| *e < look.today)?;
    let late = -look.days_until(eta);
    let detail = format!("{} said {} for {}. Ask where it is and get a new date.", o.vendor, look.when(eta), o.things());
    look.card(CardKind::Late, &o.po, &o.project, rank(18, 99 - late), format!("{} is {} late", o.code, days(late)), detail)
}

fn no_ack(look: &Look, o: &Coming) -> Option<Card> {
    let quiet = look.days_since(o.sent);
    if o.status != PoStatus::Sent.as_str() || quiet < look.ack_days {
        return None;
    }
    let detail = format!("You sent it {} ago for {}. A quick nudge will tell you whether they saw it.", days(quiet), o.things());
    look.card(CardKind::NoAck, &o.po, &o.project, rank(20, 99 - quiet), format!("{} hasn't confirmed {}", o.vendor, o.code), detail)
}

fn arriving(look: &Look, coming: &[Coming]) -> Arrivals {
    let mut soon: Vec<_> = coming.iter().filter_map(|o| Some((o.eta.filter(|e| (0..=7).contains(&look.days_until(*e)))?, o))).collect();
    soon.sort_by_key(|(eta, _)| *eta);
    soon.into_iter().filter_map(|(eta, o)| {
        let place = look.places.get(&o.project)?;
        let row = DaybookRow { text: format!("{} from {}, {}", o.things(), o.vendor, look.when(eta)), target: Some(format!("po:{}", o.po)), project_color: Some(place.color.clone()) };
        Some((o.project.clone(), row))
    }).collect()
}

struct Mark { id: Id, project: Id, name: String, item: Id, item_name: String, color: String, vendor: String, po: Option<Id>, qty: Milli, unit: String, lot: String, damaged: bool, note: String, memo: Option<Id>, cutting: Option<Id>, received: Option<At>, cut: Option<At> }

fn cuttings_and_damage(look: &Look) -> Res<Vec<Card>> {
    let marks = look.each(
        "SELECT k.*, i.project_id, i.name AS item_name, i.color, COALESCE(v.name, 'the vendor') AS vendor, f.created AS cut FROM components k JOIN items i ON i.id = k.item_id LEFT JOIN vendors v ON v.id = k.vendor_id LEFT JOIN files f ON f.id = k.cutting_file
         WHERE k.id IN (SELECT id FROM components WHERE cfa <> 'off' AND cfa = 'review' UNION ALL SELECT id FROM components WHERE damaged = 1)",
        "i.project_id", "ORDER BY k.rowid",
        |r| {
            Ok(Mark {
                id: r.get("id")?, project: r.get("project_id")?, name: r.get("name")?, item: r.get("item_id")?, item_name: r.get("item_name")?, color: r.get("color")?, vendor: r.get("vendor")?, po: r.get("po_id")?,
                qty: Milli(r.get("qty")?), unit: r.get("unit")?, lot: r.get("cfa_lot")?, damaged: r.get("damaged")?, note: r.get("receive_note")?, memo: r.get("memo_file")?, cutting: r.get("cutting_file")?,
                received: r.get::<_, Option<i64>>("received")?.map(At), cut: r.get::<_, Option<i64>>("cut")?.map(At),
            })
        },
    )?;
    Ok(marks.into_iter().filter_map(|m| {
        let card = if m.damaged { damaged(look, &m) } else { cutting(look, &m) }?;
        Some(Card { item_id: Some(m.item), component_id: Some(m.id), po_id: m.po, color: Some(m.color), ..card })
    }).collect())
}

fn damaged(look: &Look, m: &Mark) -> Option<Card> {
    let noted = if m.note.is_empty() { String::new() } else { format!("The note says “{}”. ", m.note.trim_end_matches('.')) };
    let by = m.received.map(|at| work_days_after(look.today - days_span(look.days_since(at)), CLAIM_DAYS));
    let detail = match by {
        Some(by) if by >= look.today => format!("{noted}Many vendors only take claims for {CLAIM_DAYS} working days, so ask {} for a replacement by {}.", m.vendor, look.when(by)),
        Some(_) => format!("{noted}Many vendors only take claims for {CLAIM_DAYS} working days, and those are over. Ask {} today and send the photo.", m.vendor),
        None => format!("{noted}Ask {} for a replacement today, while there's still time to claim.", m.vendor),
    };
    look.card(CardKind::Damaged, &m.id, &m.project, rank(11, 0), format!("{} arrived damaged", short(&m.item_name)), detail)
}

/// How long the trade usually waits. Each vendor's own terms win, so the words say "many" and "most".
/// Two working days to report damage: David Francis, Receiving Policy, May 2024.
const CLAIM_DAYS: u32 = 2;
/// Ten working days on a reserve while you check its cutting: HBF Textiles and Fabricut, terms of sale, read December 2026.
const HOLD_DAYS: u32 = 10;

fn days_span(n: i64) -> jiff::Span {
    jiff::Span::new().days(n)
}
/// Weekends don't count. Holidays do, so the real last day is this one or later.
fn work_days_after(from: Date, n: u32) -> Date {
    let mut day = from;
    let mut left = n;
    while left > 0 {
        day = day + days_span(1);
        if day.weekday().to_monday_zero_offset() < 5 {
            left -= 1;
        }
    }
    day
}

fn cutting(look: &Look, m: &Mark) -> Option<Card> {
    let lot = match m.lot.as_str() {
        "" => String::new(),
        lot if lot.to_lowercase().starts_with("lot") => format!(" from {lot}"),
        lot => format!(" from lot {lot}"),
    };
    let held = m.cut.map(|at| work_days_after(look.today - days_span(look.days_since(at)), HOLD_DAYS));
    let detail = format!("{} sent it{lot}. Hold it next to your memo before they cut {} {} for {}.{}", m.vendor, qty(m.qty), m.unit, short(&m.item_name), held.map_or(String::new(), |by| {
        if by >= look.today { format!(" Most mills hold the bolt {HOLD_DAYS} working days, so answer by {}.", look.when(by)) } else { " Most mills have let the bolt go by now, so ask if they still have it.".into() }
    }));
    let card = look.card(CardKind::Cutting, &m.id, &m.project, if held.is_some_and(|by| look.days_until(by) <= 2) { rank(10, 0) } else { rank(12, 0) }, format!("Check the cutting for {}", short(&m.name)), detail)?;
    Some(Card { memo_file: m.memo.clone(), cutting_file: m.cutting.clone(), ..card })
}

struct Waiting { project: Id, vendor: Option<String>, draft: Option<Id>, name: String }

/// Cleared to order and not ordered, one card for each project.
fn ready(look: &Look) -> Res<Vec<Card>> {
    let rows = look.each(
        "SELECT i.project_id, i.name, v.name AS vendor, k.po_id FROM board_columns b JOIN components k ON k.column_id = b.id JOIN items i ON i.id = k.item_id
         LEFT JOIN vendors v ON v.id = k.vendor_id WHERE b.stage = 'to_order'", "i.project_id", "ORDER BY i.project_id, v.name",
        |r| Ok(Waiting { project: r.get(0)?, name: r.get(1)?, vendor: r.get(2)?, draft: r.get(3)? }),
    )?;
    Ok(rows.chunk_by(|a, b| a.project == b.project).filter_map(|lines| ready_card(look, lines)).collect())
}

fn ready_card(look: &Look, lines: &[Waiting]) -> Option<Card> {
    let project = &lines[0].project;
    let mut drafts: Vec<&Id> = lines.iter().filter_map(|l| l.draft.as_ref()).collect();
    drafts.dedup();
    let open: Vec<_> = lines.iter().filter(|l| l.draft.is_none()).collect();
    if open.is_empty() {
        let title = if drafts.len() == 1 { "An order is written and not sent yet".into() } else { format!("{} orders are written and not sent yet", drafts.len()) };
        let card = look.card(CardKind::ReadyToOrder, project, project, rank(17, 1), title, "Look it over once more, then send it so the vendor can start.".into())?;
        return Some(Card { po_id: drafts.first().map(|d| (*d).clone()), ..card });
    }
    let mut vendors: Vec<String> = open.iter().filter_map(|l| l.vendor.clone()).collect();
    vendors.dedup();
    let homeless = open.iter().filter(|l| l.vendor.is_none()).count();
    let mut detail = match vendors.len() {
        0 => String::new(),
        1..=3 => format!("They're cleared to go to {}. Coord writes one order for each vendor.", join(&vendors)),
        n => format!("They're cleared to go to {n} vendors. Coord writes one order for each."),
    };
    if homeless > 0 {
        detail = format!("{detail} {homeless} still {} a vendor.", if homeless == 1 { "needs" } else { "need" }).trim().to_owned();
    }
    let title = if open.len() == 1 { format!("{} is ready to order", short(&open[0].name)) } else { format!("{} things are ready to order", open.len()) };
    let detail = if open.len() == 1 { detail.replace("They're cleared", "It's cleared").replace(" Coord writes one order for each vendor.", "") } else { detail };
    look.card(CardKind::ReadyToOrder, project, project, rank(17, 0), title, detail)
}

#[cfg(test)]
mod tests {
    use super::{days_span, work_days_after};
    use jiff::civil::date;

    #[test]
    fn weekends_dont_use_up_a_claim() {
        let friday = date(2026, 12, 18);
        assert_eq!(work_days_after(friday, 2), date(2026, 12, 22));
        assert_eq!(work_days_after(friday + days_span(1), 2), date(2026, 12, 22), "arrived on a Saturday");
        assert_eq!(work_days_after(date(2026, 12, 21), 10), date(2027, 1, 4), "a hold runs over two weekends");
    }
}
