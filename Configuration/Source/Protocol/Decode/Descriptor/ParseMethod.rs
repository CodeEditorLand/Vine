//! # Vine::Protocol::Decode::Descriptor::Messages::ParseMethod: decode one method
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<Protocol::Contract::Method::MethodRow>`: decodes one
//!   `MethodDescriptorProto`, trimming the leading dot from its input and
//!   output type names.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `MethodDescriptorProto`, trimming the leading dot from its input
/// and output type names.
pub(in crate::Protocol) fn Fn(Bytes: &[u8]) -> Option<Method::MethodRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Method = Method::ContractMethod::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Method.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => Method.InputType = TrimDot::Fn(Reader.BytesField()?),

			(3, 2) => Method.OutputType = TrimDot::Fn(Reader.BytesField()?),

			(5, 0) => Method.ClientStreaming = Reader.Varint()? != 0,

			(6, 0) => Method.ServerStreaming = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	let ID = Method.Name.clone();

	Some(Method::MethodRow::From_Body(ID, Method))
}

use crate::Protocol::Contract::Method;
use super::super::super::{
	Reader,
	Text::{Text, TrimDot},
};
