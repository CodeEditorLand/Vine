//! # Vine::Transfer::Uint64::Test::JSON::OtherJSONIsRefused: JSON null and non-integer numbers are refused

use serde_json::Value;

use super::super::super::FromJSON;

/// JSON null and non-integer numbers are refused.
#[test]
fn Fn() {
	assert!(FromJSON::Fn(&Value::Null).is_err());

	assert!(FromJSON::Fn(&serde_json::json!(1.5)).is_err());
}
