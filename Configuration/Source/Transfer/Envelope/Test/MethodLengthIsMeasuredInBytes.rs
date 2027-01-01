//! # Vine::Transfer::Envelope::Test::MethodLengthIsMeasuredInBytes: method length is measured in bytes, not characters

/// Method length is measured in bytes, not characters.
#[test]
fn Fn() {

	// 65 characters, 130 bytes: a character count would accept it.
	let Method = "e".repeat(65);

	let Multibyte = "é".repeat(65);

	assert_eq!(Multibyte.chars().count(), 65);

	assert_eq!(
		ValidateMethod::Fn(&Multibyte),

		Err(TransferError::TransferTransferError::MethodLength(130))
	);

	// 65 ASCII bytes is under the limit, so length alone is what refused
	// the multibyte name above.
	assert!(ValidateMethod::Fn(&Method).is_ok());
}

use super::super::ValidateMethod;

use crate::Transfer::TransferError;
