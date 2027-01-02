//! # Vine::Protocol::Decode::ParseSet: decode a `FileDescriptorSet`
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Vec<Protocol::Contract::File::FileRow>`: walks field 1 length-delimited file
//!   entries through `Reader` and `Protocol::Decode::Descriptor::Messages::ParseFile::Fn`.
//! - `MUST` stop on a malformed byte sequence and return what was decoded so
//!   far.
//!
//! ## Limits
//!
//! - Invalid UTF-8 is replaced, not rejected.

/// Decode a `FileDescriptorSet` from `Bytes`.
///
/// A malformed byte sequence stops the walk at the last complete field; the
/// caller sees what could be read rather than a fabricated record.
pub fn Fn(Bytes: &[u8]) -> Vec<File::FileRow> {
	let mut Reader = Reader::DecodeReader::New(Bytes);

	let mut Files = Vec::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		if Field == 1 && Wire == 2 {
			match Reader.BytesField() {
				Some(Encoded) => {
					match ParseFile::Fn(Encoded) {
						Some(File) => {
							Files.push(File);
						},

						None => {},
					}
				},

				None => break,
			}
		} else if Reader.Skip(Wire).is_none() {
			break;
		}
	}

	Files
}

use crate::Protocol::Contract::File;
use super::{Descriptor::Messages::ParseFile, Reader};
