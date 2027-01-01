//! # Vine::Transfer::Uint64::MaxSafeInteger: the exact JSON integer ceiling
//!
//! ## Contract
//!
//! - `Const: u64 = 9_007_199_254_740_991`: the largest integer a JavaScript
//!   `Number` represents exactly (2^53-1).
//!
//! ## Limits
//!
//! - A constant; values above it cross JSON as decimal strings.

/// The largest integer a JavaScript `Number` represents exactly (2^53-1).
pub const Const: u64 = 9_007_199_254_740_991;
