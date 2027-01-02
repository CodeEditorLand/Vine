//! # Vine::Multiplexer::Core::Codes::CodeLocalClose: synthetic local close
//!
//! ## Contract
//!
//! - `Const`: synthetic code for this side closing the stream (`-32098`).
//!
//! ## Limits
//!
//! - Synthetic; not a gRPC code.

/// Synthetic: this side closed the stream.
pub(in crate::Multiplexer) const Const: i32 = -32098;
