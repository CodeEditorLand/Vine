//! # Vine::Protocol::Decode::Descriptor::Messages::ParseMessage: decode one message
//!
//! ## Contract
//!
//! - `Fn(<Bytes>, <Package>, <Parent>) -> Option<Protocol::Contract::Message::MessageRow>`: decodes
//!   one `DescriptorProto` and qualifies its name with `Package` and `Parent`.
//! - `MUST` decode nested messages and enums after this message's own name is
//!   known, because their `FullName` resolves against it.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `DescriptorProto` and qualify its name with `Package` and
/// `Parent`.
///
/// Nested messages and enums are decoded after this message's own name is
/// known, because their `FullName` resolves against it.
pub(in crate::Protocol) fn Fn(
	Bytes: &[u8],

	Package: &str,

	Parent: &str,
) -> Option<Message::MessageRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Message = Message::ContractMessageRow::default();

	let mut MapEntry = false;

	let mut NestedRaw: Vec<&[u8]> = Vec::new();

	let mut EnumsRaw: Vec<&[u8]> = Vec::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Message.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => Message.Field.push(ParseField::Fn(Reader.BytesField()?)?),

			(3, 2) => NestedRaw.push(Reader.BytesField()?),

			(4, 2) => EnumsRaw.push(Reader.BytesField()?),

			(7, 2) => {
				MapEntry = ParseMessageOptions::Fn(Reader.BytesField()?)?;
			},

			(8, 2) => {
				Message.Oneofs.push(ParseOneof::Fn(Reader.BytesField()?)?);
			},

			_ => Reader.Skip(Wire)?,
		}
	}

	Message.MapEntry = MapEntry;

	Message.FullName = Join::Fn(
		&(if Parent.is_empty() {
			Package.to_string()
		} else {
			format!("{}.{}", Package, Parent)
		}),
		&Message.Name,
	);

	let ChildParent = if Parent.is_empty() {
		Message.Name.clone()
	} else {
		format!("{}.{}", Parent, Message.Name)
	};

	// Nested names resolve against this message's own name, which is only
	// known now, so the raw bytes are decoded here rather than in the loop.
	for Encoded in NestedRaw {
		Message.Nested.push(Fn(Encoded, Package, &ChildParent)?);
	}

	for Encoded in EnumsRaw {
		Message.Enums.push(ParseEnumeration::Fn(
			Encoded,
			Package,
			&ChildParent,
		)?);
	}

	let ID = Message.FullName.clone();

	Some(Message::MessageRow::From_Body(ID, Message))
}

use crate::Protocol::Contract::Message;
use super::{
	super::{
		super::{
			Reader,
			Text::{Join, Text},
		},
		Enums::ParseEnumeration,
	},
	ParseField,
	ParseMessageOptions,
	ParseOneof,
};
