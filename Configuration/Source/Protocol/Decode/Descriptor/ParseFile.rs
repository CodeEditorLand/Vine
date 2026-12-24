//! # Vine::Protocol::Decode::Descriptor::ParseFile: decode one file
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Option<File::Struct>`: decodes one
//!   `FileDescriptorProto`; `None` on a malformed field.
//!
//! ## Limits
//!
//! - Stops at the first malformed field.

/// Decode one `FileDescriptorProto`; `None` on a malformed field.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> Option<File::Struct> {
	let mut Reader = Reader::Struct::New(Bytes);

	let mut File = File::Struct::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => File.Name = Text::Fn(Reader.BytesField()?),

			(2, 2) => File.Package = Text::Fn(Reader.BytesField()?),

			(4, 2) => {
				let Nested =
					ParseMessage::Fn(Reader.BytesField()?, &File.Package, "")?;

				File.Messages.push(Nested);
			},

			(5, 2) => {
				let Enumeration =
					ParseEnumeration::Fn(Reader.BytesField()?, &File.Package, "")?;

				File.Enums.push(Enumeration);
			},

			(6, 2) => File.Services.push(ParseService::Fn(Reader.BytesField()?)?),

			(12, 2) => File.Syntax = Text::Fn(Reader.BytesField()?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(File)
}

use crate::Protocol::Contract::File;

use super::super::super::Reader;
use super::super::super::Text::Text;
use super::super::Enums::ParseEnumeration;
use super::{ParseMessage, ParseService};
