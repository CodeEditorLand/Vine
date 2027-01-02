//! # Vine::Protocol::Decode::Descriptor::Messages::ParseField: decode one field
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<Protocol::Contract::Field::FieldRow>`: decodes one
//!   `FieldDescriptorProto`, trimming the leading dot from `type_name`.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `FieldDescriptorProto`, trimming the leading dot from
/// `type_name`.
pub(in crate::Protocol) fn Fn(Bytes: &[u8]) -> Option<Field::FieldRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Field = Field::ContractField::default();

	while let Some((Tag, Wire)) = Reader.Tag() {
		match (Tag, Wire) {
			(1, 2) => Field.Name = Text::Fn(Reader.BytesField()?),

			(3, 0) => Field.Number = Reader.Varint()? as u32,

			(4, 0) => Field.Label = Reader.Varint()? as u32,

			(5, 0) => Field.Type = Reader.Varint()? as u32,

			(6, 2) => Field.TypeName = TrimDot::Fn(Reader.BytesField()?),

			(9, 0) => Field.OneofIndex = Some(Reader.Varint()? as u32),

			(10, 2) => Field.JSONName = Text::Fn(Reader.BytesField()?),

			(17, 0) => Field.Proto3Optional = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	let ID = Field.Name.clone();

	Some(Field::FieldRow::From_Body(ID, Field))
}

use crate::Protocol::Contract::Field;
use super::super::super::{
	Reader,
	Text::{Text, TrimDot},
};
