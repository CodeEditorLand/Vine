//! # Client::State::Shared::Operations::ValidateMessageSize: size gate
//!
//! ## Contract
//!
//! - `Fn(<Data>) -> Result<(), VineError>`: rejects payloads above
//!   `Limits::Message::Const` with `VineError::MessageTooLarge`.
//!
//! ## Limits
//!
//! - Mirrors tonic's own check; does not guarantee the peer accepts the same
//!   limit.

/// Validates that a byte payload does not exceed the maximum message size.
///
/// Rejects messages above
/// `crate::Client::State::Shared::Limits::Message::Const` to bound the
/// worst-case gRPC frame. Mirrors tonic's own check so callers don't pay the
/// codec round-trip for an oversize payload.
///
/// # Parameters
///
/// * `Data` - byte slice to validate.
///
/// # Errors
///
/// Returns `VineError::MessageTooLarge` when the payload exceeds the limit.
pub fn Fn(Data: &[u8]) -> Result<(), VineError> {
	if Data.len() > Message::Const {
		Err(VineError::MessageTooLarge {
			ActualSize: Data.len(),

			MaxSize: Message::Const,
		})
	} else {
		Ok(())
	}
}

use crate::{
	Client::State::Shared::Limits::Message,
	Error::VineError::ErrorVineError as VineError,
};
