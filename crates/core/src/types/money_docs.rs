use super::*;
use crate::{wire, words};

words! {
    pub enum ProposalStatus { Draft = "draft", Sent = "sent", Signed = "signed", Paid = "paid", Replaced = "replaced" }
    pub enum Decision { Pending = "pending", Approved = "approved", Declined = "declined" }
    pub enum InvoiceStatus { Draft = "draft", Sent = "sent", Paid = "paid" }
    pub enum InvoiceLineKind { Time = "time", Milestone = "milestone", Freight = "freight", Upfront = "upfront" }
    pub enum FieldKind { Text = "text", Signature = "signature", Initials = "initials", SignedDate = "signed_date" }
    pub enum ContractStatus { None = "none", Draft = "draft", Sent = "sent", Signed = "signed" }
}

wire! {
    /// Frozen when the proposal is sent. A draft follows its items.
    pub struct ProposalLine { pub id: Id, pub item_id: Option<Id>, pub room: String, pub name: String, pub detail: String, pub qty: u32, pub color: String, pub image: Option<Id>, pub price: Cents, pub freight: Cents, pub decision: Decision, pub comment: String }
    pub struct Proposal {
        pub id: Id, pub project_id: Id, pub version: u32, pub status: ProposalStatus, pub note: String,
        pub lines: Vec<ProposalLine>,
        /// Over all lines until signed, then over approved lines only.
        pub subtotal: Cents, pub freight: Cents, pub tax: Cents, pub total: Cents,
        pub sent: Option<At>, pub opened: Option<At>, pub signed: Option<At>, pub signed_by: String, pub paid: Option<At>,
        /// Everything recorded against it. More than `total` is a credit, and is always shown.
        pub received: Cents, pub payments: Vec<Payment>,
    }
    #[ts(optional_fields)]
    pub struct ProposalIn { pub item_ids: Vec<Id>, pub note: Option<String> }
    #[ts(optional_fields)]
    pub struct ProposalPatch { pub item_ids: Option<Vec<Id>>, pub note: Option<String> }
    pub struct Payment { pub id: Id, pub amount: Cents, pub note: String, pub day: Day }
    /// Money that arrived outside Coord: "Check 1042". No amount means exactly what is still due.
    #[ts(optional_fields)]
    pub struct PaymentIn { pub amount: Option<Cents>, pub note: String, pub on: Option<Day> }

    pub struct Timer { pub project_id: Id, pub task: String, pub started: At }
    #[ts(optional_fields)]
    pub struct TimerIn { pub project_id: Id, pub task: String }
    /// Stopping saves an entry. `discard` throws it away. `task` replaces the running label.
    #[ts(optional_fields)]
    pub struct TimerStopIn { pub task: Option<String>, pub discard: bool }
    pub struct TimeEntry { pub id: Id, pub project_id: Id, pub person: Id, pub task: String, pub day: Day, pub time: Secs,
        /// Rounded up to the studio's increment when it was saved.
        pub billed: Secs, pub billable: bool, pub invoice_id: Option<Id> }
    /// `time` accepts seconds. The app parses "1:30", "1.5" and "90m".
    #[ts(optional_fields)]
    pub struct TimeIn { pub task: String, pub day: Day, pub time: Secs, pub billable: bool, pub person: Option<Id> }
    #[ts(optional_fields)]
    pub struct TimePatch { pub task: Option<String>, pub day: Option<Day>, pub time: Option<Secs>, pub billable: Option<bool> }
    pub struct TimeSummary {
        pub total: Secs, pub billable: Secs, pub unbilled: Secs, pub budget: Option<Secs>,
        /// Prepaid only: hours the first payment covers, and how many are used.
        /// Billing starts when `used` passes `covered`.
        pub covered: Option<Secs>, pub used: Option<Secs>,
    }

    /// A part of a flat fee.
    pub struct Milestone { pub id: Id, pub name: String, pub amount: Cents, pub done: Option<At>, pub invoice_id: Option<Id> }
    #[ts(optional_fields)]
    pub struct MilestoneIn { pub name: String, pub amount: Cents }
    #[ts(optional_fields)]
    pub struct MilestonePatch { pub name: Option<String>, pub amount: Option<Cents>, pub done: Option<bool> }

    pub struct InvoiceLine { pub kind: InvoiceLineKind, pub text: String, pub detail: String, pub amount: Cents }
    pub struct Invoice {
        pub id: Id, pub project_id: Id, pub number: u32, pub status: InvoiceStatus, pub lines: Vec<InvoiceLine>, pub total: Cents,
        /// Held payment left over on a final invoice, to send back to the client.
        pub refund: Cents,
        pub is_final: bool, pub created: At, pub sent: Option<At>, pub paid: Option<At>,
        pub received: Cents, pub payments: Vec<Payment>,
    }
    /// Gathers what is unbilled under the studio's billing mode. `is_final` applies what is left of the first payment.
    #[ts(optional_fields)]
    pub struct InvoiceIn { pub is_final: bool }

    /// A box on a page of the studio's own contract. Positions are fractions of the page, from the top left.
    pub struct ContractField { pub id: Id, pub page: u32, pub x: f64, pub y: f64, pub w: f64, pub h: f64, pub kind: FieldKind,
        /// `client.name`, `client.address`, `project.name`, `upfront.name`, `upfront.amount`, `today`, or empty for a field typed in per client.
        pub fills: String, pub label: String }
    pub struct ContractTemplate { pub id: Id, pub name: String, pub file: Id, pub fields: Vec<ContractField> }
    #[ts(optional_fields)]
    pub struct TemplateIn { pub name: String, pub file: Id }
    #[ts(optional_fields)]
    pub struct TemplatePatch { pub name: Option<String>, pub fields: Option<Vec<ContractField>> }
    /// Field id to the text that goes in it.
    pub struct ContractValues { pub template_id: Id, #[ts(type = "Record<string, string>")] pub values: std::collections::BTreeMap<String, String> }

    /// Where a pending client is: contract, then first payment.
    pub struct Onboarding {
        pub contract: ContractStatus, pub template_id: Option<Id>,
        /// Known values filled in, ready to check and send.
        #[ts(type = "Record<string, string>")]
        pub values: std::collections::BTreeMap<String, String>,
        pub sent: Option<At>, pub opened: Option<At>, pub signed: Option<At>, pub signed_by: String, pub signed_file: Option<Id>,
        pub upfront: Cents, pub upfront_waived: bool, pub upfront_paid: Option<At>, pub upfront_received: Cents, pub payments: Vec<Payment>,
    }
    #[ts(optional_fields)]
    pub struct FirstPaymentIn { pub amount: Option<Cents>, pub waived: Option<bool>, /** Recording it needs no Stripe: "Check 1042". */ pub paid: Option<PaymentIn> }
}
