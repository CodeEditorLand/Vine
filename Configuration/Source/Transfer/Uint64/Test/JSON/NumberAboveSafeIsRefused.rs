//! # Vine::Transfer::Uint64::Test::JSON::NumberAboveSafeIsRefused: a JSON number above `MaxSafeInteger::Const` is refused with `RequiresString`

/// A JSON number above `MaxSafeInteger::Const` is refused with
/// `RequiresString`.
#[test]
fn Fn() {
	assert_eq!(
		FromJSON::Fn(&serde_json::json!(9007199254740993u64)),
		Err(TransferError::TransferTransferError::RequiresString(
			9007199254740993
		))
	);
}

use super::super::super::FromJSON;
use crate::Transfer::TransferError;
