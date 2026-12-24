//! # Vine::Transfer::Uint64::Test::JSON::NumberAboveSafeIsRefused: a JSON number above `MaxSafeInteger::Const` is refused with `RequiresString`

use super::super::super::FromJSON;

use crate::Transfer::TransferError;

/// A JSON number above `MaxSafeInteger::Const` is refused with `RequiresString`.
#[test]
fn Fn() {
	assert_eq!(
		FromJSON::Fn(&serde_json::json!(9007199254740993u64)),
		Err(TransferError::Enum::RequiresString(9007199254740993))
	);
}
