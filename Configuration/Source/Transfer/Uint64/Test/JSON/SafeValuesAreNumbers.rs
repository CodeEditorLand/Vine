//! # Vine::Transfer::Uint64::Test::JSON::SafeValuesAreNumbers: values at or below `MaxSafeInteger::Const` encode as JSON numbers

/// Values at or below `MaxSafeInteger::Const` encode as JSON numbers.
#[test]
fn Fn() {
	assert_eq!(ToJSON::Fn(42), serde_json::json!(42));

	assert_eq!(
		ToJSON::Fn(MaxSafeInteger::Const),
		serde_json::json!(MaxSafeInteger::Const)
	);
}

use super::super::super::MaxSafeInteger;

use super::super::super::ToJSON;
