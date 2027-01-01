//! # Vine::Transfer::Stat::Field: one StatResponse wire-field row
//!
//! ## Contract
//!
//! - `StatFieldRow`: one typed wire-field row with `Wire`
//!   (`Schema::WireField`), the `Semantic` meaning and the typed `Unit`
//!   (`Schema::Unit`).
//!
//! ## Limits
//!
//! - A row type only; the rows live in `Schema::StatResponse.Fields`.
//! - Classification: closed typed wire-field descriptor row (`Copy`,
//!   `StatFieldRow`) - descriptor/value payload, not a Container row.

/// One wire field and what it means on the semantic side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatFieldRow {
	/// The field name as declared in `Proto/Vine.proto`.
	pub Wire: WireField::Enum,

	/// The semantic attribute this field carries.
	pub Semantic: &'static str,

	/// The unit or encoding of the value.
	pub Unit: Unit::Enum,
}

use super::Schema::{Unit, WireField};
