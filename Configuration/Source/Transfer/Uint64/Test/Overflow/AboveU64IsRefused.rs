//! # Vine::Transfer::Uint64::Test::Overflow::AboveU64IsRefused: a decimal value above `u64::MAX` is refused as overflow

/// A decimal value above `u64::MAX` is refused as overflow.
#[test]
fn Fn() {
	assert_eq!(
		Parse::Fn("18446744073709551616"),
		Err(TransferError::TransferTransferError::Overflow(
			"18446744073709551616".to_string()
		))
	);
}

use super::super::super::Parse;
use crate::Transfer::TransferError;
