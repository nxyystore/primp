//! Async response alias.
//!
//! The Node binding has a single `Response` type, unlike Python's separate
//! sync/async response classes, so this re-exports the shared one.

pub use crate::response::Response;
