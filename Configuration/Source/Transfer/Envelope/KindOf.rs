//! # Vine::Transfer::Envelope::KindOf: classify the payload arm
//!
//! ## Contract
//!
//! - `Fn(<Frame>) -> Result<PayloadKind::Enum, TransferError::Enum>`:
//!   classifies the oneof arm and refuses an unset payload.
//!
//! ## Limits
//!
//! - Does not validate the payload body.

use super::PayloadKind;

use super::super::TransferError;

use crate::Generated::{Envelope, envelope::Payload};

/// Classify the envelope's payload, refusing an unset one.
///
/// # Errors
///
/// Returns `TransferError::Enum::UnsetPayload` when `payload` is `None`.
pub fn Fn(Frame:&Envelope) -> Result<PayloadKind::Enum, TransferError::Enum> {
	match &Frame.payload {
		Some(Payload::Notification(_)) => Ok(PayloadKind::Enum::Notification),

		Some(Payload::Request(_)) => Ok(PayloadKind::Enum::Request),

		Some(Payload::Response(_)) => Ok(PayloadKind::Enum::Response),

		Some(Payload::Cancel(_)) => Ok(PayloadKind::Enum::Cancel),

		None => Err(TransferError::Enum::UnsetPayload),
	}
}
