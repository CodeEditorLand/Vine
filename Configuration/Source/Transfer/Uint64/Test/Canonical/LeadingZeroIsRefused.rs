//! # Vine::Transfer::Uint64::Test::Canonical::LeadingZeroIsRefused: a leading zero is refused as non-canonical

use super::super::super::Parse;

use crate::Transfer::TransferError;

/// A leading zero is refused as non-canonical.
#[test]
fn Fn() {
	assert_eq!(
		Parse::Fn("007"),
		Err(TransferError::Enum::NotCanonical("007".to_string()))
	);
}
