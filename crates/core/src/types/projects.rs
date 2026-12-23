use super::*;
use crate::{wire, words};

words! {
    /// Pending until the contract is signed and the first payment is in or waived.
    pub enum ProjectStatus { Pending = "pending", Active = "active", Archived = "archived" }
    /// How a project's house is drawn. A picture only: nothing else depends on it.
    pub enum HouseStyle {
        Cottage = "cottage", Traditional = "traditional", Modern = "modern", Midcentury = "midcentury", Ranch = "ranch", Victorian = "victorian",
        Colonial = "colonial", AFrame = "a_frame", Craftsman = "craftsman", Farmhouse = "farmhouse", Tudor = "tudor", Spanish = "spanish",
        Townhouse = "townhouse", Building = "building", Cabin = "cabin", Beach = "beach",
    }
    pub enum Priority { High = "high", Normal = "normal", Low = "low" }
    pub enum LinkKind { Item = "item", Po = "po" }
    pub enum InstallState {
        /// Received in good condition.
        Ready = "ready",
        /// Due before install day.
        OnTheWay = "on_the_way",
        /// Due after install day, damaged, or with no date.
        AtRisk = "at_risk",
        NotOrdered = "not_ordered",
        Installed = "installed",
    }
}

wire! {
    /// One line in the sidebar.
    pub struct ProjectCard {
        pub id: Id, pub name: String, pub code: String, pub color: String, pub house: HouseStyle, pub client_name: String,
        pub status: ProjectStatus,
        /// Pinned to this person's sidebar.
        pub pinned: bool,
        /// Things waiting on someone in the studio right now.
        pub needs: u32,
    }

    pub struct Project {
        pub id: Id, pub name: String,
        /// Short code used in PO numbers: HILL gives HILL-01. Locked once a PO is sent.
        pub code: String,
        pub color: String, pub house: HouseStyle, pub status: ProjectStatus, pub pinned: bool,
        pub client_name: String, pub client_email: String, pub client_phone: String,
        /// Job site.
        pub address: String,
        pub lead: Option<Id>, pub team: Vec<Id>,
        /// Hourly rate and budgeted hours. Null until the project is active.
        pub rate: Option<Cents>, pub budget: Option<Secs>,
        pub tax: Ppm,
        pub install_date: Option<Day>,
        pub created: At,
    }

    #[ts(optional_fields)]
    pub struct ProjectIn { pub name: String, pub code: Option<String>, pub client_name: String, pub client_email: String, pub address: String, pub color: Option<String>, pub house: Option<HouseStyle>, pub lead: Option<Id>, pub team: Vec<Id>, pub rooms: Vec<String> }
    #[ts(optional_fields)]
    pub struct ProjectPatch {
        pub name: Option<String>, pub code: Option<String>, pub color: Option<String>, pub house: Option<HouseStyle>, pub pinned: Option<bool>,
        pub client_name: Option<String>, pub client_email: Option<String>, pub client_phone: Option<String>, pub address: Option<String>,
        pub lead: Option<Id>, pub team: Option<Vec<Id>>, pub rate: Option<Cents>, pub budget: Option<Secs>, pub tax: Option<Ppm>,
        pub install_date: Option<Day>, pub archived: Option<bool>,
    }

    pub struct Room { pub id: Id, pub name: String, pub budget: Cents, pub money: RoomMoney }
    /// Client prices for the room's items, by how far the client has said yes. Never costs.
    pub struct RoomMoney { pub planned: Cents, pub approved: Cents, pub paid: Cents }
    #[ts(optional_fields)]
    pub struct RoomIn { pub name: String, pub budget: Option<Cents> }
    #[ts(optional_fields)]
    pub struct RoomPatch { pub name: Option<String>, pub budget: Option<Cents>, pub position: Option<u32> }

    pub struct Task {
        pub id: Id,
        /// Null means a studio task: the website, trade accounts, taxes.
        pub project_id: Option<Id>,
        pub name: String, pub due: Option<Day>, pub priority: Priority, pub assignee: Option<Id>,
        pub link_kind: Option<LinkKind>, pub link_id: Option<Id>,
        /// The linked item's name or the PO's code.
        pub link_label: Option<String>,
        pub done: Option<At>,
    }
    #[ts(optional_fields)]
    pub struct TaskIn { pub project_id: Option<Id>, pub name: String, pub due: Option<Day>, pub priority: Option<Priority>, pub assignee: Option<Id>, pub link_kind: Option<LinkKind>, pub link_id: Option<Id> }
    #[ts(optional_fields)]
    pub struct TaskPatch { pub name: Option<String>, pub due: Option<Day>, pub priority: Option<Priority>, pub assignee: Option<Id>, pub done: Option<bool> }

    /// Something the whole team should remember.
    pub struct Note { pub id: Id, pub text: String, pub by: Id, pub at: At }
    #[ts(optional_fields)]
    pub struct NoteIn { pub text: String }

    pub struct Activity {
        pub at: At,
        /// A person's id, or null when a client, vendor or contractor did it.
        pub person: Option<Id>,
        /// "Jo", "Linen & Loom", "The Hollis family".
        pub who: String,
        /// Finishes the sentence: "approved the cutting for Wren linen".
        pub text: String,
        /// Where a click goes: `item:<id>`, `po:<id>`, `proposal:<id>`, `schedule:<id>`, `invoice:<id>`.
        pub target: Option<String>,
    }

    /// The project hub in one request.
    pub struct Hub {
        pub project: Project, pub rooms: Vec<Room>, pub items: Vec<Item>, pub cards: Vec<Card>, pub tasks: Vec<Task>,
        pub notes: Vec<Note>, pub activity: Vec<Activity>, pub time: TimeSummary,
        pub onboarding: Option<Onboarding>,
        pub proposals: u32, pub orders: u32, pub schedules: u32, pub invoices: u32,
    }

    pub struct InstallLine { pub component_id: Id, pub item_id: Id, pub room: String, pub name: String, pub state: InstallState, pub eta: Option<Day>, pub why: String }
    pub struct InstallPlan { pub date: Option<Day>, pub lines: Vec<InstallLine> }

    pub struct FileInfo { pub id: Id, pub name: String, pub mime: String, #[ts(type = "number")] pub size: i64 }
    /// A result in the jump box. `target` is like `Activity.target`, plus `project:<id>` and `vendor:<id>`.
    pub struct JumpHit { pub target: String, pub label: String, pub detail: String, pub color: Option<String> }

    pub struct Vendor {
        pub id: Id, pub name: String, pub email: String, pub phone: String, pub website: String,
        /// The studio's trade account number.
        pub account: String, pub notes: String,
        pub open_orders: u32,
        /// Average days from PO sent to acknowledged, once there are two or more.
        pub ack_days: Option<u32>,
    }
    #[ts(optional_fields)]
    pub struct VendorIn { pub name: String, pub email: Option<String>, pub phone: Option<String>, pub website: Option<String>, pub account: Option<String>, pub notes: Option<String> }
    #[ts(optional_fields)]
    pub struct VendorPatch { pub name: Option<String>, pub email: Option<String>, pub phone: Option<String>, pub website: Option<String>, pub account: Option<String>, pub notes: Option<String> }

    /// A private link to copy and send. Turning it off stops the old address for good.
    pub struct ShareLink { pub id: Id, pub audience: LinkAudience, pub url: String, pub opened: Option<At>, pub active: bool }
}
