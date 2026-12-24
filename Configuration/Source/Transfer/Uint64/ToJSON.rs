//! # Vine::Transfer::Uint64::ToJSON: exact JSON encoding
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Value`: emits a JSON number when `Value <=
//!   MaxSafeInteger::Const`, otherwise a decimal string.
//!
//! ## Limits
//!
//! - Values above the safe ceiling always become strings.

/// Encode a `uint64` for JSON: a number when exact, a string when not.
pub fn Fn(Value:u64) -> Value {
	if Value <= MaxSafeInteger::Const {
		Value::Number(Number::from(Value))
	} else {
		Value::String(Format::Fn(Value))
	}
}

use serde_json::{Number, Value};

use super::Format;

use super::MaxSafeInteger;
