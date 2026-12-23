//! Wire shapes. Rules that hold everywhere:
//! - `Out` shapes have no suffix; request bodies end in `In` (create) or `Patch` (partial edit).
//! - In a `Patch`, a missing field is unchanged. Send `""` to clear a text, date or id.
//! - Anything that reveals what the studio pays (cost, markup, margin) is an `Option` that is
//!   `null` for people whose `sees_costs` is off. Shapes in `portal` have no such field at all.
//! - `Day` is `YYYY-MM-DD`. `At` is unix seconds.
mod daybook;
mod items;
mod money_docs;
mod orders;
mod people;
mod portal;
mod projects;
mod schedules;

pub use daybook::*;
pub use items::*;
pub use money_docs::*;
pub use orders::*;
pub use people::*;
pub use portal::*;
pub use projects::*;
pub use schedules::*;

pub use crate::money::{Cents, Milli, Ppm, Secs};

pub type Id = String;
pub type Day = String;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Unix seconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct At(#[ts(type = "number")] pub i64);

/// Every error body. `message` is written for the person reading it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    /// The request field to point at, when there is one.
    pub field: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Created {
    pub id: Id,
}

/// Writes the wire derives once.
#[macro_export]
macro_rules! wire {
    ($($(#[$m:meta])* pub $kind:ident $name:ident $body:tt)*) => {
        $(#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ts_rs::TS)]
        $(#[$m])*
        pub $kind $name $body)*
    };
}
/// A closed list of names, stored in the database and sent on the wire as the same snake_case word.
#[macro_export]
macro_rules! words {
    ($($(#[$m:meta])* pub enum $name:ident { $($(#[$vm:meta])* $v:ident = $s:literal),* $(,)? })*) => {
        $(#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize, ts_rs::TS)]
        $(#[$m])*
        pub enum $name { $($(#[$vm])* #[serde(rename = $s)] $v),* }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$v),*];
            pub const fn as_str(self) -> &'static str { match self { $(Self::$v => $s),* } }
        }
        impl std::str::FromStr for $name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                match s { $($s => Ok(Self::$v),)* _ => Err(format!("unknown {}", stringify!($name))) }
            }
        })*
    };
}

#[cfg(test)]
mod export {
    use super::*;

    macro_rules! decls {
        ($cfg:expr, $($t:ty),* $(,)?) => { [$(format!("export {}\n", <$t>::decl($cfg))),*] };
    }

    /// Regenerates the web app's types. CI fails if the committed file is stale.
    #[test]
    fn typescript() {
        let cfg = &ts_rs::Config::default();
        let body = decls!(
            cfg, Cents, Ppm, Milli, Secs, At, ApiError, Created,
            BillingMode, Person, Studio, Me, SignupIn, LoginIn, InviteIn, Invite, InviteInfo, JoinIn, PersonPatch, StudioPatch,
            ProjectStatus, HouseStyle, ProjectCard, Project, ProjectIn, ProjectPatch, Room, RoomIn, RoomPatch, RoomMoney, Priority, LinkKind, Task,
            TaskIn, TaskPatch, Note, NoteIn, Activity, Hub, InstallState, InstallLine, InstallPlan, FileInfo, JumpHit, Vendor, VendorIn, VendorPatch, ShareLink,
            Pricing, ItemType, ItemTypeIn, ClientState, Journey, Component, ComponentIn, Item, ItemIn, ItemPatch, CostView, Clip, ClipIn,
            CfaStatus, FreightDecision, OrderStage, BoardColumn, ColumnIn, ColumnPatch, OrderLine, Board, MoveIn, CfaIn, ReceiveIn, PoStatus, Po, PoDetail, PoPatch, GeneratePosIn, Shipment, ShipmentIn, AckIn,
            ProposalStatus, Decision, ProposalLine, Proposal, ProposalIn, ProposalPatch, Payment, PaymentIn, TimeEntry, TimeIn, TimePatch, Timer, TimerIn, TimerStopIn, TimeSummary, Milestone, MilestoneIn, MilestonePatch,
            InvoiceStatus, InvoiceLineKind, InvoiceLine, Invoice, InvoiceIn, ContractField, FieldKind, ContractTemplate, TemplateIn, TemplatePatch, ContractStatus, Onboarding, ContractValues, FirstPaymentIn,
            ScheduleKind, ScheduleColumn, Schedule, ScheduleIn, SchedulePatch, ScheduleRow, ScheduleRowIn, ScheduleRowPatch, RowChange, Revision, ChangeReason, IssueIn,
            CardKind, Card, DaybookRow, Daybook, SnoozeIn,
            LinkAudience, OpenIn, Opened, PortalStudio, PortalHome, PortalItem, PortalStep, PortalContract, PortalProposal, PortalProposalLine, PortalInvoice, LineDecisionIn, SignIn, VendorPo, VendorPoLine, TradeHome, TradeSchedule
        )
        .concat();
        let text = format!("// Generated from crates/core by `cargo test -p coord-core`. Do not edit.\nexport type Id = string\n/** YYYY-MM-DD */\nexport type Day = string\n\n{body}");
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src/api/types.ts");
        if std::env::var_os("CI").is_some() {
            assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "run `cargo test -p coord-core` and commit web/src/api/types.ts");
        } else {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }
}
