//! # Vine::Protocol::Decode::Reader: cursor over a protobuf wire buffer
//!
//! ## Contract
//!
//! - `DecodeReader`: cursor over a protobuf wire buffer; every read returns
//!   `None` past the end or on an unsupported wire type instead of panicking.
//! - `New`, `Tag`, `Varint`, `BytesField`, `Skip`: the cursor operations.
//!
//! ## Limits
//!
//! - Does not validate field numbers beyond rejecting `0`.

/// Cursor over a protobuf wire buffer; every read returns `None` past the end
/// or on an unsupported wire type instead of panicking.
pub(in crate::Protocol) struct DecodeReader<'a> {
	/// The buffer being walked.
	Bytes: &'a [u8],

	/// Next unread offset into `Bytes`.
	Offset: usize,
}

pub mod BytesField;

pub mod New;

pub mod Skip;

pub mod Tag;

pub mod Varint;
