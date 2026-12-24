//! # Vine::Protocol::Decode::Descriptor::ParseOneof: decode one oneof name
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<String>`: decodes one `OneofDescriptorProto` into
//!   its name.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

use super::super::super::Reader;
use super::super::super::Text::Text;

/// Decode one `OneofDescriptorProto` into its name.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> Option<String> {
	let mut Reader = Reader::Struct::New(Bytes);

	let mut Name = String::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Name = Text::Fn(Reader.BytesField()?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Name)
}
