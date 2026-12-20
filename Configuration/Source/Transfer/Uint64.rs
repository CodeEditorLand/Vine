//! # Vine::Transfer::Uint64: exact 64-bit values across a JavaScript boundary
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Result<u64, TransferError>`: parses canonical decimal
//!   text (no leading zero except `"0"`, ASCII digits only, at most 20 bytes)
//!   into `u64`.
//! - `Format(<Value>) -> String`: formats a `u64` as canonical decimal text.
//! - `ToJSON(<Value>) -> Value`: emits a JSON number when `Value <=
//!   MaxSafeInteger`, otherwise a decimal string.
//! - `FromJSON(<Encoded>) -> Result<u64, TransferError>`: accepts a JSON string
//!   through `Parse`, and a JSON number only when it is an unsigned integer `<=
//!   MaxSafeInteger`.
//! - Refuses a non-canonical string: empty, leading zero, sign, whitespace, or
//!   non-digit returns `TransferError::NotCanonical` (mechanism: `Result`
//!   guards).
//! - Refuses an overflowing string: more than 20 bytes or a parse overflow
//!   returns `TransferError::Overflow` (mechanism: `Result`).
//! - Refuses a JSON number above `MaxSafeInteger`: returns
//!   `TransferError::RequiresString`; a non-integer or other JSON value returns
//!   `NotCanonical` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not accept scientific notation, signs, whitespace, or hex.
//! - Does not guarantee that a sender which already rounded a JSON number is
//!   detectable; it only refuses numbers above the safe integer.
//! - `FromJSON` does not accept JSON booleans, null, arrays, or objects.
//!
//! Because: `ChannelId`, request identifiers, `Size` and `Mtime` are `uint64`,
//! while a JavaScript `Number` holds only 53 bits exactly and silently rounds
//! above `2^53-1`.

use serde_json::{Number, Value};

use super::TransferError;

/// The largest integer a JavaScript `Number` represents exactly (2^53-1).
pub const MaxSafeInteger:u64 = 9_007_199_254_740_991;

/// Parse canonical decimal text into a `uint64`.
///
/// # Errors
///
/// Returns `TransferError::NotCanonical` for empty text, non-digits, or a
/// leading zero, and `TransferError::Overflow` for text longer than 20 bytes or
/// a value above `u64::MAX`.
pub fn Parse(Text:&str) -> Result<u64, TransferError> {

	if Text.is_empty() || Text.len() > 20 {
		return if Text.is_empty() {
			Err(TransferError::NotCanonical(Text.to_string()))
		} else {
			Err(TransferError::Overflow(Text.to_string()))
		};
	}

	V!(Guard(
		Text.bytes().all(|Byte| Byte.is_ascii_digit()),

		TransferError::NotCanonical(Text.to_string())
	));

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
///
/// # Errors
///
/// Returns `TransferError::RequiresString` for an integer above
/// `MaxSafeInteger`, and `TransferError::NotCanonical` for a string that fails
/// `Parse` or any other JSON value.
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

	/// `u64::MAX` formats and parses back unchanged.
	#[test]
	fn MaxRoundTrips() {
		let Max = u64::MAX;

		assert_eq!(Parse(&Format(Max)), Ok(Max));
	}

	/// A value above 2^53-1 round-trips exactly through decimal text.
	#[test]
	fn TwoPow53PlusOneIsExact() {
		let Value = MaxSafeInteger + 2;

		assert_eq!(Parse("9007199254740993"), Ok(Value));

		assert_eq!(Format(Value), "9007199254740993");
	}

	/// `"0"` is accepted as canonical zero.
	#[test]
	fn ZeroIsCanonical() {
		assert_eq!(Parse("0"), Ok(0));
	}

	/// A leading zero is refused as non-canonical.
	#[test]
	fn LeadingZeroIsRefused() {
		assert_eq!(
			Parse("007"),

			Err(TransferError::NotCanonical("007".to_string()))
		);
	}

	/// A leading sign is refused as non-canonical.
	#[test]
	fn SignIsRefused() {
		assert!(Parse("-1").is_err());

		assert!(Parse("+1").is_err());
	}

	/// Leading or trailing whitespace is refused as non-canonical.
	#[test]
	fn WhitespaceIsRefused() {
		assert!(Parse(" 1").is_err());

		assert!(Parse("1 ").is_err());
	}

	/// An empty string is refused as non-canonical.
	#[test]
	fn EmptyIsRefused() {
		assert!(Parse("").is_err());
	}

	/// Scientific notation is refused as non-canonical.
	#[test]
	fn NonDigitIsRefused() {
		assert!(Parse("1e3").is_err());
	}

	/// A decimal value above `u64::MAX` is refused as overflow.
	#[test]
	fn AboveU64IsRefused() {
		assert_eq!(
			Parse("18446744073709551616"),

			Err(TransferError::Overflow("18446744073709551616".to_string()))
		);
	}

	/// Values at or below `MaxSafeInteger` encode as JSON numbers.
	#[test]
	fn SafeValuesAreNumbers() {
		assert_eq!(ToJSON(42), serde_json::json!(42));

		assert_eq!(ToJSON(MaxSafeInteger), serde_json::json!(MaxSafeInteger));
	}

	/// Values above `MaxSafeInteger` encode as decimal strings.
	#[test]
	fn UnsafeValuesAreStrings() {
		assert_eq!(
			ToJSON(MaxSafeInteger + 1),

			Value::String("9007199254740992".to_string())
		);
	}

	/// A JSON number above `MaxSafeInteger` is refused with `RequiresString`.
	#[test]
	fn NumberAboveSafeIsRefused() {
		let Encoded = serde_json::json!(9007199254740993u64);

		assert_eq!(
			FromJSON(&Encoded),

			Err(TransferError::RequiresString(9007199254740993))
		);
	}

	/// A decimal string above `MaxSafeInteger` is accepted.
	#[test]
	fn StringAboveSafeIsAccepted() {
		let Encoded = Value::String("18446744073709551615".to_string());

		assert_eq!(FromJSON(&Encoded), Ok(u64::MAX));
	}

	/// JSON null and non-integer numbers are refused.
	#[test]
	fn OtherJSONIsRefused() {
		assert!(FromJSON(&Value::Null).is_err());

		assert!(FromJSON(&serde_json::json!(1.5)).is_err());
	}
}
