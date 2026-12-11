//! Error helpers shared by the Node bindings.
//!
//! Keeps the napi `Status` choices in one place so every binding surface maps
//! failures consistently (bad input -> `InvalidArg`, everything else ->
//! `GenericFailure`).

use napi::bindgen_prelude::{Error, Status};

/// Map a user-supplied argument problem to a JS `TypeError`-style error.
pub fn invalid_arg<E: std::fmt::Display>(e: E) -> Error {
    Error::new(Status::InvalidArg, e.to_string())
}

/// Map a runtime failure (network, parse, IO) to a generic JS error.
pub fn generic<E: std::fmt::Display>(e: E) -> Error {
    Error::new(Status::GenericFailure, e.to_string())
}
