//! # Vine::Protocol::Decode::Descriptor::Messages::ParseMessageOptions: map-entry flag
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<bool>`: decodes `MessageOptions` and returns its
//!   `map_entry` flag (field 7).
//!
//! ## Limits
//!
//! - Defaults to `false` when the field is absent.

/// Decode `MessageOptions` and return its `map_entry` flag (field 7).
pub(in crate::Protocol) fn Fn(Bytes: &[u8]) -> Option<bool> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut MapEntry = false;

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(7, 0) => MapEntry = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(MapEntry)
}

use super::super::super::Reader;
