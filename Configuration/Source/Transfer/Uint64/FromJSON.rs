//! # Vine::Transfer::Uint64::FromJSON: exact JSON decoding
//!
//! ## Contract
//!
//! - `Fn(<Encoded>) -> Result<u64, TransferError::TransferTransferError>`:
//!   accepts a JSON string through `Parse::Fn`, and a JSON number only when it
//!   is an unsigned integer `<= MaxSafeInteger::Const`.
//! - Refuses a JSON number above `MaxSafeInteger::Const`: returns
//!   `TransferError::TransferTransferError::RequiresString`; a non-integer or
//!   other JSON value returns `NotCanonical`.
//!
//! ## Limits
//!
//! - Does not accept JSON booleans, null, arrays, or objects.

/// Decode a JSON `uint64`, accepting a number only within the safe range.
///
/// # Errors
///
/// Returns `TransferError::TransferTransferError::RequiresString` for an
/// integer above `MaxSafeInteger::Const`, and
/// `TransferError::TransferTransferError::NotCanonical` for a string that fails
/// `Parse::Fn` or any other JSON value.
pub fn Fn(
	Encoded: &Value,
) -> Result<u64, TransferError::TransferTransferError> {
	match Encoded {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(Value) if Value <= MaxSafeInteger::Const => Ok(Value),

				Some(Value) => {
					Err(TransferError::TransferTransferError::RequiresString(
						Value,
					))
				},

				None => {
					Err(TransferError::TransferTransferError::NotCanonical(
						Number.to_string(),
					))
				},
			}
		},

		Value::String(Text) => Parse::Fn(Text),

		Other => {
			Err(TransferError::TransferTransferError::NotCanonical(
				Other.to_string(),
			))
		},
	}
}

use serde_json::{Number, Value};

use super::{super::TransferError, MaxSafeInteger, Parse};
