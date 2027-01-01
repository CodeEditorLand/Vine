//! # Vine::Transfer::Envelope::ValidateWholeMessage: encoded-size ceiling
//!
//! ## Contract
//!
//! - `Fn(<Frame>, <Max>) -> Result<usize,
//!   TransferError::TransferTransferError>`: measures `encoded_len()` of the
//!   whole envelope and returns it when `<= Max`, otherwise refuses with the
//!   actual and max sizes.
//!
//! ## Limits
//!
//! - Measures the encoded envelope only; it does not validate the payload.

/// Measure the encoded envelope and refuse one above `Max`.
///
/// # Errors
///
/// Returns `TransferError::TransferTransferError::WholeMessageTooLarge` when
/// `encoded_len()` exceeds `Max`.
pub fn Fn(
	Frame: &Envelope,

	Max: usize,
) -> Result<usize, TransferError::TransferTransferError> {
	let Actual = Frame.encoded_len();

	if Actual > Max {
		Err(TransferError::TransferTransferError::WholeMessageTooLarge {
			Actual,
			Max,
		})
	} else {
		Ok(Actual)
	}
}

use prost::Message;

use super::super::TransferError;
use crate::Generated::Envelope;
