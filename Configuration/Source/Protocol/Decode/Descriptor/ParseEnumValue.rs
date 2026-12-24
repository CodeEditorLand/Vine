//! # Vine::Protocol::Decode::Descriptor::ParseEnumValue: decode one enum value
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<(String, i32)>`: decodes one
//!   `EnumValueDescriptorProto` into its name and number.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `EnumValueDescriptorProto` into its name and number.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> Option<(String, i32)> {
	let mut Reader = Reader::Struct::New(Bytes);

	let mut Name = String::new();

	let mut Number = 0i32;

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Name = Text::Fn(Reader.BytesField()?),

			(2, 0) => Number = Reader.Varint()? as i32,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some((Name, Number))
}

use super::super::super::Reader;
use super::super::super::Text::Text;
