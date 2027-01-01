//! # Vine::Transfer::Envelope::Test::WholeMessageCountsTheEnvelopeOverhead: the whole encoded envelope, not just the payload, is measured against the ceiling

/// The whole encoded envelope, not just the payload, is measured against
/// the ceiling.
#[test]
fn Fn() {

	let Payload = vec![0u8; 64];

	let Frame = Notification("method", Payload.clone());

	// The payload alone fits...
	assert!(Payload.len() <= 64);

	// ...but the encoded envelope does not.
	assert_eq!(
		ValidateWholeMessage::Fn(&Frame, 64),

		Err(TransferError::TransferTransferError::WholeMessageTooLarge {
			Actual:Frame.encoded_len(),
			Max:64,
		})
	);

	// At its actual size it passes, so the check is a ceiling, not a ban.
	assert_eq!(
		ValidateWholeMessage::Fn(&Frame, Frame.encoded_len()),

		Ok(Frame.encoded_len())
	);
}

use prost::Message;

use super::{
	super::ValidateWholeMessage,
	Support::Notification::Fn as Notification,
};

use crate::Transfer::TransferError;
