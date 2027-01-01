//! # Vine::Transfer::Uint64::Test::Canonical::LeadingZeroIsRefused: a leading zero is refused as non-canonical

/// A leading zero is refused as non-canonical.
#[test]
fn Fn() {
	assert_eq!(
		Parse::Fn("007"),
		Err(TransferError::TransferTransferError::NotCanonical(
			"007".to_string()
		))
	);
}

use super::super::super::Parse;
use crate::Transfer::TransferError;
