//! # Vine::Protocol::Decode::Descriptor::ParseService: decode one service
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<Service::Struct>`: decodes one
//!   `ServiceDescriptorProto` and its methods.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

use crate::Protocol::Contract::Service;

use super::super::super::Reader;
use super::super::super::Text::Text;
use super::ParseMethod;

/// Decode one `ServiceDescriptorProto` and its methods.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> Option<Service::Struct> {
	let mut Reader = Reader::Struct::New(Bytes);

	let mut Service = Service::Struct::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Service.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => Service.Methods.push(ParseMethod::Fn(Reader.BytesField()?)?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Service)
}
