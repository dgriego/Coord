//! Documents Coord prints: purchase orders, proposals, schedules, invoices, signed contracts.
//! Typst sets the pages. What people typed reaches it as data, never as markup.
mod contract;
mod docs;
mod press;
mod sample;
pub mod show;

pub use contract::{Signing, page_count, signed_contract};
pub use docs::{Head, To, invoice, proposal, purchase_order, schedule};
pub use press::{Pictures, Stuck};
pub use sample::sample_contract;
