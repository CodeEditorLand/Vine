//! # Vine::Protocol::Decode::Reader::New: position at the start
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Struct`: a reader positioned at the start of `Bytes`.
//!
//! ## Limits
//!
//! - Does not copy the buffer.

impl<'a> DecodeReader<'a> {
	/// A reader positioned at the start of `Bytes`.
	pub(in crate::Protocol) fn New(Bytes: &'a [u8]) -> Self {
		Self { Bytes, Offset: 0 }
	}
}

use super::DecodeReader;
