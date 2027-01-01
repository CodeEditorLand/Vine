//! # Vine::Transfer::Envelope::KindOf: classify the payload arm
//!
//! ## Contract
//!
//! - `Fn(<Frame>) -> Result<PayloadKind::EnvelopePayloadKind,
//!   TransferError::TransferTransferError>`: classifies the oneof arm and
//!   refuses an unset payload.
//!
//! ## Limits
//!
//! - Does not validate the payload body.

/// Classify the envelope's payload, refusing an unset one.
///
/// # Errors
///
/// Returns `TransferError::TransferTransferError::UnsetPayload` when `payload`
/// is `None`.
pub fn Fn(
	Frame: &Envelope,
) -> Result<
	PayloadKind::EnvelopePayloadKind,
	TransferError::TransferTransferError,
> {
	match &Frame.payload {
		Some(Payload::Notification(_)) => {
			Ok(PayloadKind::EnvelopePayloadKind::Notification)
		},

		Some(Payload::Request(_)) => {
			Ok(PayloadKind::EnvelopePayloadKind::Request)
		},

		Some(Payload::Response(_)) => {
			Ok(PayloadKind::EnvelopePayloadKind::Response)
		},

		Some(Payload::Cancel(_)) => {
			Ok(PayloadKind::EnvelopePayloadKind::Cancel)
		},

		None => Err(TransferError::TransferTransferError::UnsetPayload),
	}
}

use super::{super::TransferError, PayloadKind};
use crate::Generated::{Envelope, envelope::Payload};
