//! # Vine::Protocol::Decode::Reader::Varint: read a base-128 varint
//!
//! ## Contract
//!
//! - `Fn(&mut self) -> Option<u64>`: reads a base-128 varint; `None` on
//!   truncation or a shift past 63 bits.
//!
//! ## Limits
//!
//! - No overlong-encoding validation beyond the 64-bit shift bound.

impl<'a> DecodeReader<'a> {

	/// Read a base-128 varint; `None` on truncation or a shift past 63 bits.
	pub(in crate::Protocol) fn Varint(&mut self) -> Option<u64> {
		let mut Result = 0u64;

		let mut Shift = 0u32;

		loop {
			let Byte = *self.Bytes.get(self.Offset)?;

			self.Offset += 1;

			Result |= u64::from(Byte & 0x7F) << Shift;

			if Byte & 0x80 == 0 {
				return Some(Result);
			}

			Shift += 7;

			if Shift >= 64 {
				return None;
			}
		}
	}
}

use super::DecodeReader;
