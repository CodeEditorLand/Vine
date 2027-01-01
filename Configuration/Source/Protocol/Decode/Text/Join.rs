//! # Vine::Protocol::Decode::Text::Join: qualify a name
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Name>) -> String`: joins a qualification prefix and a name,
//!   leaving the name bare when the prefix is empty.
//!
//! ## Limits
//!
//! - No escaping or validation.

/// Join a qualification prefix and a name, leaving the name bare when the
/// prefix is empty.
pub(in crate::Protocol) fn Fn(Prefix: &str, Name: &str) -> String {
	if Prefix.is_empty() {
		Name.to_string()
	} else {
		format!("{}.{}", Prefix, Name)
	}
}
