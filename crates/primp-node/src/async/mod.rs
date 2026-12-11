//! Async request execution.
//!
//! Node bindings are always async, so this module replaces Python's separate
//! `AsyncClient` with the request-options type and the shared execution path.

pub mod client;
pub mod response;
