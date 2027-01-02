//! # Vine::Multiplexer::Core::Codes::CodeCanceled: gRPC `CANCELLED`
//!
//! ## Contract
//!
//! - `Const`: gRPC `CANCELLED` (`1`).
//!
//! ## Limits
//!
//! - A wire constant.

/// gRPC `CANCELLED`.
pub(in crate::Multiplexer) const Const: i32 = 1;
