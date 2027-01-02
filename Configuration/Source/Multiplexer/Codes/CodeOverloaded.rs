//! # Vine::Multiplexer::Core::Codes::CodeOverloaded: gRPC `RESOURCE_EXHAUSTED`
//!
//! ## Contract
//!
//! - `Const`: gRPC `RESOURCE_EXHAUSTED` (`8`).
//!
//! ## Limits
//!
//! - A wire constant.

/// gRPC `RESOURCE_EXHAUSTED`.
pub(in crate::Multiplexer) const Const: i32 = 8;
