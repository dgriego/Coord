use super::*;
use crate::{wire, words};

words! {
    pub enum OrderStage { ToOrder = "to_order", Sent = "sent", Acknowledged = "acknowledged", Making = "making", Shipped = "shipped", Received = "received", Installed = "installed" }
    /// Cutting for approval: the vendor's cutting is checked against the memo sample before the fabric ships.
    pub enum CfaStatus {
        /// Not a fabric that needs one.
        Off = "off",
        /// Asked for, not here yet.
        Waiting = "waiting",
        /// Here. The studio decides.
        Review = "review",
        Approved = "approved",
        /// Refused. A new cutting is on its way.
        Rejected = "rejected",
    }
    pub enum PoStatus { Draft = "draft", Sent = "sent", Acknowledged = "acknowledged", Shipped = "shipped", Received = "received", Cancelled = "cancelled" }
}

wire! {
    /// Built-in columns can be renamed and recolored, not deleted. Studios add their own,
    /// each sitting at a stage, so "Backordered" still counts as acknowledged.
    pub struct BoardColumn { pub id: Id, pub name: String, pub color: String, pub stage: OrderStage, pub builtin: bool, pub count: u32 }
    #[ts(optional_fields)]
    pub struct ColumnIn { pub name: String, pub color: String, pub stage: OrderStage, pub after: Option<Id> }
    #[ts(optional_fields)]
    pub struct ColumnPatch { pub name: Option<String>, pub color: Option<String>, pub position: Option<u32> }

    /// One component on the procurement board.
    pub struct OrderLine {
        pub id: Id, pub item_id: Id, pub name: String, pub item_name: String, pub color: String,
        pub project_id: Id, pub project_code: String, pub project_color: String,
        pub vendor_id: Option<Id>, pub vendor_name: Option<String>, pub po_id: Option<Id>, pub po_code: Option<String>,
        pub column_id: Id, pub stage: OrderStage, pub com: bool, pub eta: Option<Day>,
        /// "No acknowledgment in 6 days", "Late", "Damaged", "Cutting to approve".
        pub flag: Option<String>,
    }
    /// `lines` holds the first page of every column, or one flat page when `?view=list`.
    pub struct Board { pub columns: Vec<BoardColumn>, pub lines: Vec<OrderLine>, pub total: u32, pub flagged: u32 }
    #[ts(optional_fields)]
    pub struct MoveIn { pub column_id: Id }

    #[ts(optional_fields)]
    pub struct CfaIn { pub approve: bool, pub note: Option<String> }
    #[ts(optional_fields)]
    pub struct ReceiveIn { pub component_ids: Vec<Id>, pub damaged: bool, pub note: String, pub photo: Option<Id> }

    pub struct Shipment { pub id: Id, pub carrier: String, pub number: String,
        /// The carrier's own tracking page, when Coord knows the carrier.
        pub track_url: Option<String>, pub shipped: Option<Day>, pub eta: Option<Day>, pub note: String }
    #[ts(optional_fields)]
    pub struct ShipmentIn { pub carrier: String, pub number: String, pub shipped: Option<Day>, pub eta: Option<Day>, pub note: Option<String> }

    pub struct Po {
        pub id: Id, pub code: String, pub project_id: Id, pub vendor_id: Id, pub vendor_name: String, pub status: PoStatus,
        pub sent: Option<At>, pub acknowledged: Option<At>, pub vendor_ref: String, pub eta: Option<Day>, pub ship_to: String,
        pub total: Option<Cents>, pub lines: u32, pub flag: Option<String>,
    }
    pub struct PoDetail { pub po: Po, pub notes: String, pub components: Vec<Component>, pub item_ids: Vec<Id>, pub ack_file: Option<FileInfo>, pub shipments: Vec<Shipment>, pub link: Option<ShareLink>, pub activity: Vec<Activity> }
    #[ts(optional_fields)]
    pub struct PoPatch { pub notes: Option<String>, pub ship_to: Option<String>, pub eta: Option<Day>, pub vendor_ref: Option<String> }
    /// Groups everything cleared to order by vendor and ship-to. One draft PO each.
    #[ts(optional_fields)]
    pub struct GeneratePosIn { /** Empty means everything ready. */ pub component_ids: Vec<Id> }
    #[ts(optional_fields)]
    pub struct AckIn { pub vendor_ref: Option<String>, pub eta: Option<Day>, pub file: Option<Id> }
}
