use super::*;
use crate::{wire, words};
use std::collections::BTreeMap;

words! {
    /// What a schedule is for. It takes only pieces of its own kind, and `other` takes anything.
    pub enum ScheduleKind { Lighting = "lighting", Plumbing = "plumbing", Finishes = "finishes", Hardware = "hardware", Windows = "windows", Appliances = "appliances", Furniture = "furniture", Other = "other" }
}

wire! {
    /// A key is a field of the row, or the name of one of its `details`.
    pub struct ScheduleColumn { pub key: String, pub label: String }
    /// Lighting, plumbing, finishes. What the contractor builds from.
    pub struct Schedule { pub id: Id, pub project_id: Id, pub name: String, pub kind: ScheduleKind, pub columns: Vec<ScheduleColumn>,
        /// "L" suggests L-1, L-2. Every tag stays editable, to match the floor plan.
        pub prefix: String,
        pub rows: Vec<ScheduleRow>, pub revisions: Vec<Revision>,
        /// What is different from the last issued revision.
        pub changes: Vec<RowChange> }
    #[ts(optional_fields)]
    pub struct ScheduleIn { pub name: String, pub prefix: String,
        /// Left out, the name says.
        pub kind: Option<ScheduleKind> }
    #[ts(optional_fields)]
    pub struct SchedulePatch { pub name: Option<String>, pub prefix: Option<String> }
    pub struct ScheduleRow { pub id: Id, pub item_id: Option<Id>, pub tag: String, pub name: String, pub location: String, pub qty: u32, pub finish: String, pub spec: String, pub notes: String,
        /// What the kind's own columns say, by key. Revisions from before there were any have none.
        #[serde(default)]
        #[ts(type = "Record<string, string>")]
        pub details: BTreeMap<String, String>,
        /// The line's own photo, or its piece's.
        pub image: Option<Id> }
    /// With `item_id`, blank fields fill from the item. Without it, the row stands alone (contractor buys it).
    #[ts(optional_fields)]
    pub struct ScheduleRowIn { pub item_id: Option<Id>, pub tag: Option<String>, pub name: Option<String>, pub location: Option<String>, pub qty: Option<u32>, pub finish: Option<String>, pub spec: Option<String>, pub notes: Option<String>, pub image: Option<Id>,
        #[ts(optional, type = "Record<string, string>")]
        pub details: Option<BTreeMap<String, String>> }
    /// Only the `details` sent change.
    #[ts(optional_fields)]
    pub struct ScheduleRowPatch { pub tag: Option<String>, pub name: Option<String>, pub location: Option<String>, pub qty: Option<u32>, pub finish: Option<String>, pub spec: Option<String>, pub notes: Option<String>, pub image: Option<Id>,
        #[ts(optional, type = "Record<string, string>")]
        pub details: Option<BTreeMap<String, String>> }
    pub struct RowChange { pub row_id: Id, pub tag: String, pub name: String,
        /// "Quantity 10 → 12", "Added", "Removed".
        pub what: String, pub reason: String, pub day: Option<Day> }
    pub struct Revision { pub number: u32, pub issued: At, pub by: Id, pub note: String, pub changes: Vec<RowChange> }
    pub struct ChangeReason { pub row_id: Id, pub reason: String, pub day: Day }
    /// Every changed row needs a reason and a date. The first issue needs none.
    #[ts(optional_fields)]
    pub struct IssueIn { pub note: String, pub reasons: Vec<ChangeReason> }
}
