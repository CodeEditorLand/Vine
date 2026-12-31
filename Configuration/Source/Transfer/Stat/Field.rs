//! # Vine::Transfer::Stat::Field: one wire field and its meaning
//!
//! ## Contract
//!
//! - `Struct`: one wire field with its `Wire` name, `Semantic` meaning, and
//!   `Unit`.
//! - `Const: &[Struct]`: maps the four `StatResponse` wire fields to their
//!   semantic meaning and unit.
//!
//! ## Limits
//!
//! - A declaration only; the mapping is asserted in tests.
//! - Classification: closed const wire-field descriptor table (`Copy`,
//!   `Field::Const`) — descriptor/value payload, not a Container row.

pub mod Const;

/// One wire field and what it means on the semantic side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatFieldRow {
	/// The field name as declared in `Proto/Vine.proto`.
	pub Wire:&'static str,

	/// The semantic attribute this field carries.
	pub Semantic:&'static str,

	/// The unit or encoding of the value.
	pub Unit:&'static str,
}
