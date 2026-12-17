//! # Transfer::Uint64: exact 64-bit values across a JavaScript boundary
//!
//! ## What this is
//!
//! Canonical decimal text for `uint64` values, plus the JSON policy: a value up
//! to 2^53-1 may be a JSON number, anything above it must be a decimal string.
//!
//! ## Why it exists
//!
//! `ChannelId`, request identifiers, `Size` and `Mtime` are `uint64`. A
//! JavaScript `Number` holds 53 bits exactly, so `JSON.parse` silently rounds
//! `9007199254740993` to `9007199254740992`. Cocoon's loader already requests
//! `longs: String`; this module makes the same rule explicit on the Rust side.
//!
//! ## What it refuses
//!
//! - A leading zero, a sign, whitespace, a non-digit, an empty string, or a
//!   value above `u64::MAX`.
//! - A JSON *number* above 2^53-1: exactness requires a string, and accepting
//!   the number would launder a value that was already rounded by the sender.

use serde_json::{Number, Value};

use super::TransferError;

/// The largest integer a JavaScript `Number` represents exactly (2^53-1).
pub const MaxSafeInteger:u64 = 9_007_199_254_740_991;

/// Parse canonical decimal text into a `uint64`.
pub fn Parse(Text:&str) -> Result<u64, TransferError> {

	if Text.is_empty() || Text.len() > 20 {
		return if Text.is_empty() {
			Err(TransferError::NotCanonical(Text.to_string()))
		} else {
			Err(TransferError::Overflow(Text.to_string()))
		};
	}

	if !Text.bytes().all(|Byte| Byte.is_ascii_digit()) {
		return Err(TransferError::NotCanonical(Text.to_string()));
	}

	if Text.len() > 1 && Text.starts_with('0') {
		return Err(TransferError::NotCanonical(Text.to_string()));
	}

	Text.parse::<u64>().map_err(|_| TransferError::Overflow(Text.to_string()))
}

/// Format a `uint64` as canonical decimal text.
pub fn Format(Value:u64) -> String { Value.to_string() }

/// Encode a `uint64` for JSON: a number when exact, a string when not.
pub fn ToJSON(Value:u64) -> Value {

	if Value <= MaxSafeInteger {
		Value::Number(Number::from(Value))
	} else {
		Value::String(Format(Value))
	}
}

/// Decode a JSON `uint64`, accepting a number only within the safe range.
pub fn FromJSON(Encoded:&Value) -> Result<u64, TransferError> {

	match Encoded {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(Value) if Value <= MaxSafeInteger => Ok(Value),

				Some(Value) => Err(TransferError::RequiresString(Value)),

				None => Err(TransferError::NotCanonical(Number.to_string())),
			}
		},

		Value::String(Text) => Parse(Text),

		Other => Err(TransferError::NotCanonical(Other.to_string())),
	}
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn MaxRoundTrips() {
		let Max = u64::MAX;

		assert_eq!(Parse(&Format(Max)), Ok(Max));
	}

	#[test]
	fn TwoPow53PlusOneIsExact() {
		let Value = MaxSafeInteger + 2;

		assert_eq!(Parse("9007199254740993"), Ok(Value));

		assert_eq!(Format(Value), "9007199254740993");
	}

	#[test]
	fn ZeroIsCanonical() {
		assert_eq!(Parse("0"), Ok(0));
	}

	#[test]
	fn LeadingZeroIsRefused() {
		assert_eq!(
			Parse("007"),

			Err(TransferError::NotCanonical("007".to_string()))
		);
	}

	#[test]
	fn SignIsRefused() {
		assert!(Parse("-1").is_err());

		assert!(Parse("+1").is_err());
	}

	#[test]
	fn WhitespaceIsRefused() {
		assert!(Parse(" 1").is_err());

		assert!(Parse("1 ").is_err());
	}

	#[test]
	fn EmptyIsRefused() {
		assert!(Parse("").is_err());
	}

	#[test]
	fn NonDigitIsRefused() {
		assert!(Parse("1e3").is_err());
	}

	#[test]
	fn AboveU64IsRefused() {
		assert_eq!(
			Parse("18446744073709551616"),

			Err(TransferError::Overflow("18446744073709551616".to_string()))
		);
	}

	#[test]
	fn SafeValuesAreNumbers() {
		assert_eq!(ToJSON(42), serde_json::json!(42));

		assert_eq!(ToJSON(MaxSafeInteger), serde_json::json!(MaxSafeInteger));
	}

	#[test]
	fn UnsafeValuesAreStrings() {
		assert_eq!(
			ToJSON(MaxSafeInteger + 1),

			Value::String("9007199254740992".to_string())
		);
	}

	#[test]
	fn NumberAboveSafeIsRefused() {
		let Encoded = serde_json::json!(9007199254740993u64);

		assert_eq!(
			FromJSON(&Encoded),

			Err(TransferError::RequiresString(9007199254740993))
		);
	}

	#[test]
	fn StringAboveSafeIsAccepted() {
		let Encoded = Value::String("18446744073709551615".to_string());

		assert_eq!(FromJSON(&Encoded), Ok(u64::MAX));
	}

	#[test]
	fn OtherJSONIsRefused() {
		assert!(FromJSON(&Value::Null).is_err());

		assert!(FromJSON(&serde_json::json!(1.5)).is_err());
	}
}
