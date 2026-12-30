//! # Vine::Transfer::Stat::Absent: attributes the wire cannot carry
//!
//! ## Contract
//!
//! - `Const: &[&str]`: semantic attributes the typed reply cannot carry
//!   (`creationTime`, link type, `permissions`).
//!
//! ## Limits
//!
//! - A declaration only; it does not detect absent attributes at runtime.

/// Semantic attributes the typed reply cannot carry.
pub const Const:&[&str] = &[
	"creationTime (ctime)",

	"fileType: symbolic link and dangling link",

	"permissions",
];
