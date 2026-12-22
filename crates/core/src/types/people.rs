use super::*;
use crate::{wire, words};

words! {
    /// How the studio charges for design time. One choice for the whole studio.
    pub enum BillingMode {
        /// The first payment buys hours. Nothing more is billed until they are used up.
        Prepaid = "prepaid",
        /// The first payment is held. Hours are invoiced as they go; the payment comes off the final invoice.
        Held = "held",
        /// A fixed fee paid in parts. Hours are tracked for the studio only.
        Flat = "flat",
        /// No first payment. Every billable hour is invoiced.
        Plain = "plain",
    }
}

wire! {
    pub struct Person {
        pub id: Id,
        pub name: String,
        /// "Senior designer". Free text, for people, not permissions.
        pub title: String,
        pub color: String,
        /// Owners manage the team and studio settings, and always see costs.
        pub owner: bool,
        /// Off hides cost, markup and margin everywhere, including on POs.
        pub sees_costs: bool,
        /// False once removed. Their past work keeps their name.
        pub active: bool,
    }

    pub struct Studio {
        pub name: String,
        pub address: String,
        /// Default ship-to for purchase orders.
        pub ship_to: String,
        pub tz: String,
        pub billing: BillingMode,
        /// The studio's own word for the first payment: retainer, deposit, design fee.
        pub upfront_name: String,
        pub upfront_default: Cents,
        pub rate: Cents,
        /// Default markup on new items. Null without `sees_costs`.
        pub markup: Option<Ppm>,
        pub tax: Ppm,
        /// Billable time rounds up to this many minutes.
        pub increment_min: u32,
        /// "Checks to…, or wire to…". Shown to clients beside what they owe.
        pub pay_instructions: String,
        /// Days before a sent PO with no acknowledgment, or a quiet proposal, reaches the Daybook.
        pub ack_days: u32,
        pub proposal_days: u32,
    }

    /// Everything the app needs to start.
    pub struct Me {
        pub person: Person,
        pub studio: Studio,
        pub people: Vec<Person>,
        pub timer: Option<Timer>,
        /// Today in the studio's time zone.
        pub today: Day,
    }

    #[ts(optional_fields)]
    pub struct SignupIn { pub studio_name: String, pub name: String, pub email: String, pub password: String, pub tz: String }
    #[ts(optional_fields)]
    pub struct LoginIn { pub email: String, pub password: String }
    pub struct PasswordIn { pub current: String, pub password: String }
    #[ts(optional_fields)]
    pub struct InviteIn { pub name: String, pub title: String, pub owner: bool, pub sees_costs: bool }
    /// `url` is shown once, to copy and send.
    pub struct Invite { pub id: Id, pub name: String, pub url: String, pub expires: At }
    pub struct InviteInfo { pub studio_name: String, pub name: String }
    #[ts(optional_fields)]
    pub struct JoinIn { pub token: String, pub name: String, pub email: String, pub password: String }
    #[ts(optional_fields)]
    pub struct PersonPatch { pub name: Option<String>, pub title: Option<String>, pub color: Option<String>, pub owner: Option<bool>, pub sees_costs: Option<bool>, pub active: Option<bool> }
    #[ts(optional_fields)]
    pub struct StudioPatch {
        pub name: Option<String>, pub address: Option<String>, pub ship_to: Option<String>, pub tz: Option<String>,
        pub billing: Option<BillingMode>, pub upfront_name: Option<String>, pub upfront_default: Option<Cents>, pub rate: Option<Cents>,
        pub markup: Option<Ppm>, pub tax: Option<Ppm>, pub increment_min: Option<u32>, pub pay_instructions: Option<String>,
        pub ack_days: Option<u32>, pub proposal_days: Option<u32>,
    }
}
