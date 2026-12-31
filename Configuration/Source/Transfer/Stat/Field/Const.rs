//! # Vine::Transfer::Stat::Field::Const: the four StatResponse fields
//!
//! ## Contract
//!
//! - `Const: &[Struct]`: maps `IsFile`, `IsDirectory`, `Size` and `Mtime` to
//!   their semantic meaning and unit.
//!
//! ## Limits
//!
//! - A declaration only; asserted against the compiled descriptor in tests.

/// The four fields `StatResponse` declares.
pub const Const:&[StatFieldRow] = &[
	StatFieldRow {
		Semantic:"fileType is a regular file",

		Unit:"bool",

		Wire:"IsFile",
	},
	StatFieldRow {
		Semantic:"fileType is a directory",

		Unit:"bool",

		Wire:"IsDirectory",
	},
	StatFieldRow { Semantic:"size", Unit:"bytes (u64, exact)", Wire:"Size" },
	StatFieldRow {
		Semantic:"modificationTime",

		Unit:"milliseconds since the Unix epoch (u64, exact)",

		Wire:"Mtime",
	},
];

use super::StatFieldRow;
