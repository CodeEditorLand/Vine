//! # Vine::Protocol::Decode::Descriptor::Enums::ParseEnumeration: decode one enum
//!
//! ## Contract
//!
//! - `Fn(<Bytes>, <Package>, <Parent>) -> Option<Protocol::Contract::Enumeration::EnumerationRow>`:
//!   decodes one `EnumDescriptorProto` and qualifies its name with `Package`
//!   and `Parent`.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `EnumDescriptorProto` and qualify its name with `Package` and
/// `Parent`.
pub(in crate::Protocol) fn Fn(
	Bytes: &[u8],

	Package: &str,

	Parent: &str,
) -> Option<Enumeration::EnumerationRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Enumeration = Enumeration::ContractEnumeration::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Enumeration.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => {
				Enumeration
					.Values
					.push(ParseEnumValue::Fn(Reader.BytesField()?)?);
			},

			_ => Reader.Skip(Wire)?,
		}
	}

	Enumeration.FullName = Join::Fn(
		&(if Parent.is_empty() {
			Package.to_string()
		} else {
			format!("{}.{}", Package, Parent)
		}),
		&Enumeration.Name,
	);

	let ID = Enumeration.FullName.clone();

	Some(Enumeration::EnumerationRow::From_Body(ID, Enumeration))
}

use crate::Protocol::Contract::Enumeration;
use super::{
	super::super::{
		Reader,
		Text::{Join, Text},
	},
	ParseEnumValue,
};
