use super::*;
use crate::{wire, words};

words! {
    /// Things Coord notices by itself. Each has one obvious next step.
    pub enum CardKind {
        /// A cutting to compare with the memo sample. `component_id`.
        Cutting = "cutting",
        /// Due after install day. `component_id`, `po_id`.
        MissesInstall = "misses_install",
        Damaged = "damaged",
        /// Past its date and not here. `po_id`.
        Late = "late",
        /// Sent, and quiet for too long. `po_id`.
        NoAck = "no_ack",
        /// The client signed. Record the payment. `proposal_id`.
        Signed = "signed",
        /// Paid for and not ordered. `project_id`.
        ReadyToOrder = "ready_to_order",
        /// The client said no, with a comment. `item_id`.
        Declined = "declined",
        /// Sent, and no answer yet. `proposal_id`.
        QuietClient = "quiet_client",
        /// The next step to bring a pending client on board. `project_id`.
        Onboarding = "onboarding",
        /// Freight is over or under the estimate. `item_id`.
        Freight = "freight",
        /// The prepaid hours are nearly used, or used. `project_id`.
        HoursLow = "hours_low",
        /// Items add up to more than the room's budget. `project_id`.
        OverBudget = "over_budget",
        /// A timer has been on for more than eight hours.
        LongTimer = "long_timer",
        /// A task that is high priority or due within three days. `task`.
        Task = "task",
    }
}

wire! {
    pub struct Card {
        /// Stable while the reason lasts, so snoozing works: `cutting:<component id>`.
        pub key: String,
        pub kind: CardKind,
        pub project_id: Option<Id>, pub project_name: Option<String>, pub project_color: Option<String>,
        /// A whole sentence a person would say. "Approve the cutting for the sofa's fabric".
        pub title: String,
        /// One or two sentences: what happened, and why it matters now.
        pub detail: String,
        pub assignee: Option<Id>,
        pub item_id: Option<Id>, pub component_id: Option<Id>, pub po_id: Option<Id>, pub proposal_id: Option<Id>,
        pub task: Option<Task>,
        /// Two pictures or colors to compare: memo then cutting. Null when there is nothing to show.
        pub memo_file: Option<Id>, pub cutting_file: Option<Id>, pub color: Option<String>,
        /// Two amounts to compare: estimate then actual. Client-safe amounts only.
        pub was: Option<Cents>, pub now: Option<Cents>,
        /// Smaller is more urgent.
        pub rank: u32,
    }
    /// A quiet reward: what moved forward since yesterday.
    pub struct DaybookRow { pub text: String, pub target: Option<String>, pub project_color: Option<String> }
    pub struct Daybook {
        pub cards: Vec<Card>,
        pub snoozed: u32,
        /// Cards and tasks finished today by this person.
        pub cleared_today: u32,
        /// Good things that happened in the last day: "The Hollis family signed proposal 2".
        pub good_news: Vec<DaybookRow>,
        /// Arriving in the next seven days, soonest first.
        pub arriving: Vec<DaybookRow>,
    }
    #[ts(optional_fields)]
    pub struct SnoozeIn { pub key: String, /** Defaults to tomorrow. */ pub until: Option<Day> }
}
