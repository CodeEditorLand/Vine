//! # Vine::Protocol::Decode::Text::Text: lossy descriptor string
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: a descriptor string field; invalid UTF-8 is
//!   replaced rather than rejected.
//!
//! ## Limits
//!
//! - Lossy decoding only.

/// A descriptor string field. Invalid UTF-8 is replaced rather than rejected:
/// the schema is compiler-produced, and a lossy name is still evidence.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> String {

	String::from_utf8_lossy(Bytes).into_owned()
}
