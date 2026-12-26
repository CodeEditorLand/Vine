//! # Vine::Transfer::Uint64::Test::JSON::StringAboveSafeIsAccepted: a decimal string above `MaxSafeInteger::Const` is accepted

/// A decimal string above `MaxSafeInteger::Const` is accepted.
#[test]
fn Fn() {

	assert_eq!(
		FromJSON::Fn(&Value::String("18446744073709551615".to_string())),

		Ok(u64::MAX)
	);
}

use serde_json::Value;

use super::super::super::FromJSON;
