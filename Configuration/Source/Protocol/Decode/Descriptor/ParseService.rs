//! # Vine::Protocol::Decode::Descriptor::Messages::ParseService: decode one service
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<Protocol::Contract::Service::ServiceRow>`: decodes one
//!   `ServiceDescriptorProto` and its methods.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `ServiceDescriptorProto` and its methods.
pub(in crate::Protocol) fn Fn(Bytes: &[u8]) -> Option<Service::ServiceRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Service = Service::ContractService::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Service.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => {
				Service.Methods.push(ParseMethod::Fn(Reader.BytesField()?)?)
			},

			_ => Reader.Skip(Wire)?,
		}
	}

	let ID = Service.Name.clone();

	Some(Service::ServiceRow::From_Body(ID, Service))
}

use crate::Protocol::Contract::Service;
use super::{
	super::super::{Reader, Text::Text},
	ParseMethod,
};
