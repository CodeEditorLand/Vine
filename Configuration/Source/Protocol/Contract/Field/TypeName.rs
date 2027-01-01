//! # Vine::Protocol::Contract::Field::TypeName: the scalar type name
//!
//! ## Contract
//!
//! - `Fn(&self) -> &'static str`: the protobuf scalar type name for this field,
//!   or `"message"` / `"enum"` for a resolved reference.
//!
//! ## Limits
//!
//! - Test-only helper; does not validate the type number beyond the table.

impl ContractField {

	/// The protobuf scalar type name for this field, or `"message"` /
	/// `"enum"` for a resolved reference.
	pub fn TypeName(&self) -> &'static str {
		match self.Type {
			1 => "double",

			2 => "float",

			3 => "int64",

			4 => "uint64",

			5 => "int32",

			6 => "fixed64",

			7 => "fixed32",

			8 => "bool",

			9 => "string",

			10 => "group",

			11 => "message",

			12 => "bytes",

			13 => "uint32",

			14 => "enum",

			15 => "sfixed32",

			16 => "sfixed64",

			17 => "sint32",

			18 => "sint64",

			_ => "unknown",
		}
	}
}

use super::ContractField;
