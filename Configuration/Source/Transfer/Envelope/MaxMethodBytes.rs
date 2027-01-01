//! # Vine::Transfer::Envelope::MaxMethodBytes: method-name byte ceiling
//!
//! ## Contract
//!
//! - `Const: usize = 128`: the longest method name accepted on the wire, in
//!   bytes.
//!
//! ## Limits
//!
//! - A constant; callers cannot override it.

/// The longest method name accepted on the wire, in bytes.
pub const Const: usize = 128;
