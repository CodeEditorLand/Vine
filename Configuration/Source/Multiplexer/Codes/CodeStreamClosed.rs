//! # Vine::Multiplexer::Core::Codes::CodeStreamClosed: synthetic peer close
//!
//! ## Contract
//!
//! - `Const`: synthetic code for the peer's stream closing (`-32099`).
//!
//! ## Limits
//!
//! - Synthetic; not a gRPC code.

/// Synthetic: the peer's stream closed.
pub(in crate::Multiplexer) const Const: i32 = -32099;
