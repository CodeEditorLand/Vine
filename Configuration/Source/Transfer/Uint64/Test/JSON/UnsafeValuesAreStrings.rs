//! # Vine::Transfer::Uint64::Test::JSON::UnsafeValuesAreStrings: values above `MaxSafeInteger::Const` encode as decimal strings

use serde_json::Value;

use super::super::super::MaxSafeInteger;

use super::super::super::ToJSON;

/// Values above `MaxSafeInteger::Const` encode as decimal strings.
#[test]
fn Fn() {
	assert_eq!(
		ToJSON::Fn(MaxSafeInteger::Const + 1),
		Value::String("9007199254740992".to_string())
	);
}
