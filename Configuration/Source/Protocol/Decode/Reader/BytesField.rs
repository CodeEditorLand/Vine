//! # Vine::Protocol::Decode::Reader::BytesField: read a length-delimited slice
//!
//! ## Contract
//!
//! - `Fn(&mut self) -> Option<&'a [u8]>`: reads a length-delimited slice;
//!   `None` when the length runs past the buffer.
//!
//! ## Limits
//!
//! - Does not copy; borrows the buffer.

impl<'a> DecodeReader<'a> {

	/// Read a length-delimited slice; `None` when the length runs past the
	/// buffer.
	pub(in crate::Protocol) fn BytesField(&mut self) -> Option<&'a [u8]> {
		let Length = usize::try_from(self.Varint()?).ok()?;

		let End = self.Offset.checked_add(Length)?;

		let Slice = self.Bytes.get(self.Offset..End)?;

		self.Offset = End;

		Some(Slice)
	}
}

use super::DecodeReader;
