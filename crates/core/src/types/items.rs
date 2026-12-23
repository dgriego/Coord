use super::*;
use crate::{wire, words};

words! {
    /// What the client has said about an item.
    pub enum ClientState { None = "none", Proposed = "proposed", Approved = "approved", Declined = "declined", Paid = "paid" }
    /// How far an item has come. An item is only as far along as its slowest component.
    pub enum Journey {
        Specified = "specified", Proposed = "proposed", Approved = "approved", Paid = "paid", Ordered = "ordered",
        Acknowledged = "acknowledged", Making = "making", Shipped = "shipped", Received = "received", Installed = "installed",
    }
}

wire! {
    #[serde(tag = "mode", rename_all = "snake_case")]
    pub enum Pricing { Markup { markup: Ppm }, Fixed { price: Cents } }

    /// A studio-wide template: extra fields for a kind of item. One level of subtypes.
    pub struct ItemType { pub id: Id, pub parent_id: Option<Id>, pub name: String,
        /// This type's own fields. A subtype also shows its parent's, first.
        pub fields: Vec<String>, pub used: u32 }
    #[ts(optional_fields)]
    pub struct ItemTypeIn { pub parent_id: Option<Id>, pub name: String, pub fields: Vec<String> }

    /// One thing bought from one vendor. A sofa can be a frame from one and fabric from another.
    pub struct Component {
        pub id: Id, pub name: String, pub vendor_id: Option<Id>, pub vendor_name: Option<String>,
        pub qty: Milli, pub unit: String,
        pub unit_cost: Option<Cents>,
        /// Customer's own material: ships to the workroom that uses it, and gets a cutting for approval.
        pub com: bool,
        /// Free text. Empty means the studio's receiving address.
        pub ship_to: String,
        pub po_id: Option<Id>, pub po_code: Option<String>,
        /// Null until the item is cleared to order.
        pub column_id: Option<Id>, pub stage: Option<OrderStage>,
        pub eta: Option<Day>,
        pub cfa: CfaStatus, pub cfa_lot: String,
        /// The studio's memo sample, and the cutting the vendor sent.
        pub memo_file: Option<Id>, pub cutting_file: Option<Id>,
        /// Taken when it arrived, usually of damage.
        pub receive_photo: Option<Id>,
        /// True when it's on a PO that has been sent: name, vendor, quantity and cost are fixed.
        pub locked: bool,
    }
    #[ts(optional_fields)]
    pub struct ComponentIn { /** Keep to edit an existing component, omit to add one. */ pub id: Option<Id>, pub name: String, pub vendor_id: Option<Id>, pub qty: Milli, pub unit: String, pub unit_cost: Option<Cents>, pub com: bool, pub ship_to: String }

    pub struct CostView { pub cost: Cents, pub margin: Cents, pub pricing: Pricing }

    pub struct Item {
        pub id: Id, pub project_id: Id, pub room_id: Id, pub name: String, pub type_id: Option<Id>, pub qty: u32,
        /// The schedule it belongs on: the one the studio picked, or what its type and name say.
        pub schedule: Option<ScheduleKind>,
        /// Usually the main material. Fills the card when there is no photo.
        pub color: String, pub image: Option<Id>, pub source_url: String, pub notes: String,
        /// Field name to value, for the fields its type asks for.
        #[ts(type = "Record<string, string>")]
        pub specs: serde_json::Map<String, serde_json::Value>,
        pub components: Vec<Component>,
        pub costs: Option<CostView>,
        /// What the client pays before freight and tax.
        pub price: Cents,
        /// The client signed for this price and freight, so neither moves, whatever it ends up costing.
        pub agreed: bool,
        pub freight: Cents, pub freight_actual: Option<Cents>, pub freight_decision: Option<FreightDecision>,
        pub client: ClientState,
        /// The client's own words when they approved or declined.
        pub client_note: String,
        pub journey: Journey,
        /// One short phrase when it needs attention: "Cutting to approve".
        pub flag: Option<String>,
        pub position: u32,
    }
    #[ts(optional_fields)]
    pub struct ItemIn { pub room_id: Id, pub name: String, pub type_id: Option<Id>, pub qty: Option<u32>, pub color: Option<String>, pub image: Option<Id>, pub source_url: Option<String>, pub notes: Option<String>,
        #[ts(optional, type = "Record<string, string>")]
        pub specs: Option<serde_json::Map<String, serde_json::Value>>,
        pub pricing: Option<Pricing>, pub freight: Option<Cents>, pub components: Vec<ComponentIn> }
    /// `components`, when present, is the whole list. Leaving out a locked one is refused.
    /// People without `sees_costs` can edit everything except `pricing` and `unit_cost`, which are ignored.
    #[ts(optional_fields)]
    pub struct ItemPatch { pub room_id: Option<Id>, pub name: Option<String>, pub type_id: Option<Id>, pub schedule: Option<ScheduleKind>, pub qty: Option<u32>, pub color: Option<String>, pub image: Option<Id>, pub source_url: Option<String>, pub notes: Option<String>,
        #[ts(optional, type = "Record<string, string>")]
        pub specs: Option<serde_json::Map<String, serde_json::Value>>,
        pub pricing: Option<Pricing>, pub freight: Option<Cents>, pub freight_actual: Option<Cents>, pub freight_decision: Option<FreightDecision>, pub position: Option<u32>, pub components: Option<Vec<ComponentIn>> }

    #[ts(optional_fields)]
    pub struct ClipIn { pub url: String }
    /// What Coord could read from a product page. Nothing is saved until the item is.
    pub struct Clip { pub url: String, pub name: String, pub vendor_name: String, pub brand: String, pub model: String, pub price: Option<Cents>, pub description: String, pub image: Option<Id>, pub color: Option<String> }
}

words! {
    /// When freight came in over or under the estimate.
    pub enum FreightDecision { Bill = "bill", Absorb = "absorb" }
}
