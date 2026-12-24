//! # Vine::Transfer::Uint64::FromJSON: exact JSON decoding
//!
//! ## Contract
//!
//! - `Fn(<Encoded>) -> Result<u64, TransferError::Enum>`: accepts a JSON string
//!   through `Parse::Fn`, and a JSON number only when it is an unsigned integer
//!   `<= MaxSafeInteger::Const`.
//! - Refuses a JSON number above `MaxSafeInteger::Const`: returns
//!   `TransferError::Enum::RequiresString`; a non-integer or other JSON value
//!   returns `NotCanonical`.
//!
//! ## Limits
//!
//! - Does not accept JSON booleans, null, arrays, or objects.

use serde_json::{Number, Value};

use super::MaxSafeInteger;

use super::Parse;

use super::super::TransferError;

/// Decode a JSON `uint64`, accepting a number only within the safe range.
///
/// # Errors
///
/// Returns `TransferError::Enum::RequiresString` for an integer above
/// `MaxSafeInteger::Const`, and `TransferError::Enum::NotCanonical` for a
/// string that fails `Parse::Fn` or any other JSON value.
pub fn Fn(Encoded:&Value) -> Result<u64, TransferError::Enum> {
	match Encoded {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(Value) if Value <= MaxSafeInteger::Const => Ok(Value),

				Some(Value) => {
					Err(TransferError::Enum::RequiresString(Value))
				},

				None => {
					Err(TransferError::Enum::NotCanonical(Number.to_string()))
				},
			}
		},

		Value::String(Text) => Parse::Fn(Text),

		Other => Err(TransferError::Enum::NotCanonical(Other.to_string())),
	}
}
