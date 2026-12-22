//! Cards about people outside: what a client answered, what they haven't, and what to do about it.
use crate::error::Res;
use crate::model::View;
use crate::routes::notice::{Look, days, rank, short};
use crate::routes::proposals::load_rated;
use coord_core::types::*;
use coord_paper::show::money;

pub fn cards(look: &Look) -> Res<Vec<Card>> {
    let mut out = declined(look)?;
    out.extend(proposals(look)?);
    out.extend(look.places.iter().filter(|(_, p)| p.pending).filter_map(|(id, _)| onboarding(look, id)));
    Ok(out)
}

fn declined(look: &Look) -> Res<Vec<Card>> {
    let rows = look.each(
        "SELECT i.id, i.project_id, i.name, i.color, i.client_note,
           (SELECT l.proposal_id FROM proposal_lines l WHERE l.item_id = i.id AND l.decision = 'declined' ORDER BY l.rowid DESC LIMIT 1) AS proposal
         FROM items i WHERE i.client = 'declined' AND i.cleared IS NULL", "i.project_id", "ORDER BY i.rowid",
        |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, Option<Id>>(5)?)),
    )?;
    Ok(rows.into_iter().filter_map(|(id, project, name, color, note, proposal)| {
        let client = &look.places.get(&project)?.client;
        let detail = if note.is_empty() { "They didn't say why. It's worth asking before you go looking again.".into() } else { format!("“{note}” Find something closer, or take it off the list.") };
        let card = look.card(CardKind::Declined, &id, &project, rank(22, 0), format!("{client} said no to {}", short(&name)), detail)?;
        Some(Card { item_id: Some(id), proposal_id: proposal, color: Some(color), ..card })
    }).collect())
}

fn proposals(look: &Look) -> Res<Vec<Card>> {
    let ids = look.each("SELECT p.id FROM proposals p WHERE p.status IN ('sent', 'signed')", "p.project_id", "", |r| r.get::<_, Id>(0))?;
    let all = load_rated(look.c, &ids)?;
    Ok(all.iter().filter_map(|(p, _)| {
        let card = if p.status == ProposalStatus::Signed { signed(look, p) } else { quiet(look, p) }?;
        Some(Card { proposal_id: Some(p.id.clone()), ..card })
    }).collect())
}

fn signed(look: &Look, p: &Proposal) -> Option<Card> {
    if look.view == View::NoCosts {
        return None;
    }
    let due = p.total - p.received;
    let detail = if p.received.0 > 0 {
        format!("{} of {} is in. Once the last {} lands, everything they approved can be ordered.", money(p.received), money(p.total), money(due))
    } else {
        format!("{} is due. Record it when it lands, and everything they approved can be ordered.", money(due))
    };
    let title = format!("{} signed proposal {}", look.places.get(&p.project_id)?.client, p.version);
    let card = look.card(CardKind::Signed, &p.id, &p.project_id, rank(16, 0), title, detail)?;
    Some(Card { now: Some(due), ..card })
}

fn quiet(look: &Look, p: &Proposal) -> Option<Card> {
    let waited = look.days_since(p.sent?);
    if waited < look.proposal_days {
        return None;
    }
    let answered = p.lines.iter().filter(|l| l.decision != Decision::Pending).count();
    let detail = match p.opened {
        None => "They haven't opened it yet, so it may be buried in their inbox. Send the link again with a friendly word.".into(),
        Some(_) if answered > 0 => format!("They've answered {answered} of {}. Ask if something is making them hesitate.", p.lines.len()),
        Some(at) if look.days_since(at) == 0 => "They opened it today, so it's on their mind. A short hello could settle it.".into(),
        Some(at) => format!("They opened it {} ago and haven't answered. A short hello could settle it.", days(look.days_since(at))),
    };
    let title = format!("Proposal {} has been with {} for {}", p.version, inside(&look.places.get(&p.project_id)?.client), days(waited));
    look.card(CardKind::QuietClient, &p.id, &p.project_id, rank(23, 99 - waited), title, detail)
}

/// "The Hollis family" in the middle of a sentence.
fn inside(client: &str) -> String {
    client.strip_prefix("The ").map_or_else(|| client.to_owned(), |rest| format!("the {rest}"))
}

/// The one next step. While the client is simply reading the contract there isn't one.
fn onboarding(look: &Look, project: &Id) -> Option<Card> {
    let p = look.places.get(project)?;
    let (client, name, first) = (&p.client, &p.name, &look.upfront_name);
    let (group, title, detail) = match p.contract {
        ContractStatus::None | ContractStatus::Draft => {
            let and = if p.upfront_done { String::new() } else { format!(" and the {first} is in") };
            (21, format!("Send {} the contract", inside(client)), format!("{name} starts once it's signed{and}. Everything Coord knows is already filled in."))
        }
        ContractStatus::Sent => {
            let waited = p.contract_sent.map_or(0, |at| look.days_since(at));
            if waited < look.proposal_days {
                return None;
            }
            (23, format!("{client} has had the contract for {}", days(waited)), "It isn't signed yet. A short hello could be all it takes.".into())
        }
        ContractStatus::Signed if p.upfront_done || look.view == View::NoCosts => return None,
        ContractStatus::Signed if p.upfront.0 == 0 => (21, format!("{client} signed. Next, the {first}"), format!("Type the amount, or waive it, and {name} can start.")),
        ContractStatus::Signed if p.received.0 > 0 => (21, format!("{client} signed. Part of the {first} is in"), format!("{} of {} so far. {name} starts when the rest lands.", money(p.received), money(p.upfront))),
        ContractStatus::Signed => (21, format!("{client} signed. Next, the {first}"), format!("{} is due. Record it when it lands, or waive it, and {name} can start.", money(p.upfront))),
    };
    look.card(CardKind::Onboarding, project, project, rank(group, 0), title, detail)
}
