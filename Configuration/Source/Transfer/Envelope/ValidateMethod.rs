//! # Vine::Transfer::Envelope::ValidateMethod: method-name byte bounds
//!
//! ## Contract
//!
//! - `Fn(<Method>) -> Result<(), TransferError::TransferTransferError>`:
//!   requires a method name of 1..=128 bytes (`MaxMethodBytes::Const`),
//!   measured with `str::len`.
//!
//! ## Limits
//!
//! - Measures bytes, not characters.

/// Validate a method name by its byte length.
///
/// # Errors
///
/// Returns `TransferError::TransferTransferError::MethodLength` when the length
/// is `0` or above `MaxMethodBytes::Const`.
pub fn Fn(Method: &str) -> Result<(), TransferError::TransferTransferError> {
	let Length = Method.len();

	if Length == 0 || Length > MaxMethodBytes::Const {
		Err(TransferError::TransferTransferError::MethodLength(Length))
	} else {
		Ok(())
	}
}

use super::{super::TransferError, MaxMethodBytes};
