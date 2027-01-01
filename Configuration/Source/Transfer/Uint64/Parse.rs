//! # Vine::Transfer::Uint64::Parse: canonical decimal parsing
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<u64, TransferError::TransferTransferError>`: parses
//!   canonical decimal text (no leading zero except `"0"`, ASCII digits only,
//!   at most 20 bytes) into `u64`.
//! - Refuses a non-canonical string: empty, leading zero, sign, whitespace, or
//!   non-digit returns `TransferError::TransferTransferError::NotCanonical`.
//! - Refuses an overflowing string: more than 20 bytes or a parse overflow
//!   returns `TransferError::TransferTransferError::Overflow`.
//!
//! ## Limits
//!
//! - Does not accept scientific notation, signs, whitespace, or hex.

/// Parse canonical decimal text into a `uint64`.
///
/// # Errors
///
/// Returns `TransferError::TransferTransferError::NotCanonical` for empty text,
/// non-digits, or a leading zero, and
/// `TransferError::TransferTransferError::Overflow` for text longer than 20
/// bytes or a value above `u64::MAX`.
pub fn Fn(Text: &str) -> Result<u64, TransferError::TransferTransferError> {
	if Text.is_empty() || Text.len() > 20 {
		return if Text.is_empty() {
			Err(TransferError::TransferTransferError::NotCanonical(
				Text.to_string(),
			))
		} else {
			Err(TransferError::TransferTransferError::Overflow(
				Text.to_string(),
			))
		};
	}

	V!(Guard(
		Text.bytes().all(|Byte| Byte.is_ascii_digit()),
		TransferError::TransferTransferError::NotCanonical(Text.to_string())
	));

	if Text.len() > 1 && Text.starts_with('0') {
		return Err(TransferError::TransferTransferError::NotCanonical(
			Text.to_string(),
		));
	}

	Text.parse::<u64>().map_err(|_| {
		TransferError::TransferTransferError::Overflow(Text.to_string())
	})
}

use super::super::TransferError;
