//! # Vine::Protocol::Decode::Text::TrimDot: drop one leading dot
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: decodes a length-delimited string and drops one
//!   leading `.`, as `type_name` fields carry it.
//!
//! ## Limits
//!
//! - Invalid UTF-8 is replaced.

/// Decode a length-delimited string and drop one leading `.`, as `type_name`
/// fields carry it.
pub(in crate::Protocol) fn Fn(Bytes:&[u8]) -> String {

	let Text = String::from_utf8_lossy(Bytes);

	Text.strip_prefix('.').unwrap_or(&Text).to_string()
}
