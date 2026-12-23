//! The shared contract: every shape that crosses the wire, and the money rules.
//!
//! TypeScript types in `web/src/api/types.ts` are generated from here (`cargo test -p coord-core`),
//! so the server and the web app cannot drift apart.
pub mod kinds;
pub mod money;
pub mod types;
