//! What people outside the studio see. These shapes have no cost, markup, margin or vendor field,
//! except `VendorPo`, which shows a vendor its own order and nothing about the client.
use super::*;
use crate::{wire, words};

words! {
    pub enum LinkAudience { Client = "client", Vendor = "vendor", Trade = "trade" }
    /// Order progress in the client's words.
    pub enum PortalStep { Choosing = "choosing", Approved = "approved", Ordered = "ordered", Making = "making", OnItsWay = "on_its_way", Arrived = "arrived", Installed = "installed" }
}

wire! {
    #[ts(optional_fields)]
    pub struct OpenIn { pub token: String }
    pub struct Opened { pub link_id: Id, pub audience: LinkAudience }
    pub struct PortalStudio { pub name: String, pub pay_instructions: String }

    pub struct PortalItem { pub name: String, pub room: String, pub qty: u32, pub color: String, pub image: Option<Id>, pub step: PortalStep, pub eta: Option<Day> }
    /// Everything the client needs, on one page.
    pub struct PortalHome {
        pub studio: PortalStudio, pub project_name: String, pub client_name: String, pub color: String, pub house: HouseStyle,
        pub contract: Option<PortalContract>, pub proposals: Vec<PortalProposal>, pub items: Vec<PortalItem>, pub invoices: Vec<PortalInvoice>,
        pub install_date: Option<Day>,
    }
    pub struct PortalContract { pub file: Id, pub fields: Vec<ContractField>, #[ts(type = "Record<string, string>")] pub values: std::collections::BTreeMap<String, String>, pub signed: Option<At>, pub signed_by: String,
        pub upfront_name: String, pub upfront: Cents, pub upfront_paid: bool,
        /// Changes whenever anything they'd be signing does.
        pub stamp: String }
    pub struct PortalProposalLine { pub id: Id, pub room: String, pub name: String, pub detail: String, pub qty: u32, pub color: String, pub image: Option<Id>, pub price: Cents, pub freight: Cents, pub decision: Decision, pub comment: String }
    /// Totals cover the approved lines, so they move as the client decides.
    pub struct PortalProposal { pub id: Id, pub version: u32, pub status: ProposalStatus, pub note: String, pub lines: Vec<PortalProposalLine>, pub subtotal: Cents, pub freight: Cents, pub tax: Cents, pub total: Cents, pub received: Cents, pub signed: Option<At>, pub signed_by: String,
        /// Changes whenever anything they'd be signing does.
        pub stamp: String }
    pub struct PortalInvoice { pub id: Id, pub number: u32, pub status: InvoiceStatus, pub lines: Vec<InvoiceLine>, pub total: Cents, pub received: Cents, pub sent: Option<At> }
    #[ts(optional_fields)]
    pub struct LineDecisionIn { pub decision: Decision, pub comment: Option<String> }
    /// Typing a name is the signature.
    #[ts(optional_fields)]
    pub struct SignIn { pub name: String,
        /// The `stamp` of the page they were looking at. If it changed since, they look again first.
        pub seen: Option<String> }

    pub struct VendorPoLine { pub id: Id, pub name: String, pub qty: Milli, pub unit: String, pub unit_cost: Cents, pub amount: Cents, pub cfa: CfaStatus, pub cfa_note: String, pub cutting_file: Option<Id>, pub damaged: bool }
    pub struct VendorPo { pub studio: String, pub code: String, pub status: PoStatus, pub ship_to: String, pub notes: String, pub lines: Vec<VendorPoLine>, pub total: Cents, pub vendor_ref: String, pub eta: Option<Day>, pub shipments: Vec<Shipment> }

    pub struct TradeSchedule { pub id: Id, pub name: String, pub kind: ScheduleKind, pub columns: Vec<ScheduleColumn>, pub revision: Revision, pub rows: Vec<ScheduleRow> }
    /// Issued revisions only. Unissued edits never show.
    pub struct TradeHome { pub studio: String, pub project_name: String, pub schedules: Vec<TradeSchedule> }
}
