//! # Vine::Protocol::Decode::Reader::Tag: read a field key
//!
//! ## Contract
//!
//! - `Fn(&mut self) -> Option<(u32, u8)>`: reads a field key and splits it into
//!   `(Field, Wire)`; `None` at the end of the buffer or on field number `0`.
//!
//! ## Limits
//!
//! - Stops at the first malformed varint.

impl<'a> DecodeReader<'a> {

	/// Read a field key and split it into `(Field, Wire)`; `None` at the end of
	/// the buffer or on field number `0`.
	pub(in crate::Protocol) fn Tag(&mut self) -> Option<(u32, u8)> {
		let Key = self.Varint()?;

		let Field = (Key >> 3) as u32;

		let Wire = (Key & 0x07) as u8;

		if Field == 0 {
			return None;
		}

		Some((Field, Wire))
	}
}

use super::DecodeReader;
