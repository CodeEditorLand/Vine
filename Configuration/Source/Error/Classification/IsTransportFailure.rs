//! # Vine::Error::Classification::IsTransportFailure: transport predicate
//!
//! ## Contract
//!
//! - `Fn(<Status>) -> bool`: `true` only when `Of::Fn` returns
//!   `Class::ClassificationClass::Transport`.
//!
//! ## Limits
//!
//! - Does not inspect the message, the endpoint or call history.

/// True only when the status is transport-level evidence.
pub fn Fn(Status:&tonic::Status) -> bool {

	Of::Fn(Status) == Class::ClassificationClass::Transport
}

use super::{Class, Of};
