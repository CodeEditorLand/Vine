//! # Vine::Protocol::Decode::Reader::Skip: skip one wire value
//!
//! ## Contract
//!
//! - `Fn(&mut self, <Wire>) -> Option<()>`: skips a value of wire type `Wire`;
//!   `None` on an unsupported wire type or a truncated value.
//!
//! ## Limits
//!
//! - Supports wire types 0, 1, 2 and 5 only.

impl<'a> DecodeReader<'a> {

	/// Skip a value of wire type `Wire`; `None` on an unsupported wire type or
	/// a truncated value.
	pub(in crate::Protocol) fn Skip(&mut self, Wire:u8) -> Option<()> {
		match Wire {
			0 => {
				self.Varint()?;
			},

			1 => {
				self.Offset = self.Offset.checked_add(8)?;

				if self.Offset > self.Bytes.len() {
					return None;
				}
			},

			2 => {
				self.BytesField()?;
			},

			5 => {
				self.Offset = self.Offset.checked_add(4)?;

				if self.Offset > self.Bytes.len() {
					return None;
				}
			},

			_ => return None,
		}

		Some(())
	}
}

use super::DecodeReader;
