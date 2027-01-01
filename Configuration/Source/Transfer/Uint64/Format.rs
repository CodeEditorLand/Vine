//! # Vine::Transfer::Uint64::Format: canonical decimal formatting
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: formats a `u64` as canonical decimal text.
//!
//! ## Limits
//!
//! - Decimal only; no sign or grouping.

/// Format a `uint64` as canonical decimal text.
pub fn Fn(Value: u64) -> String { Value.to_string() }
