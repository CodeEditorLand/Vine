//! # Vine::Transfer::Envelope::Test::UnsetPayloadIsRefused: an envelope with no payload is refused by both `KindOf::Fn` and `Validate::Fn`

use super::super::KindOf;

use super::super::Validate;

use crate::Generated::Envelope;

use crate::Transfer::TransferError;

/// An envelope with no payload is refused by both `KindOf::Fn` and
/// `Validate::Fn`.
#[test]
fn Fn() {
	let Frame = Envelope { channel_id:0, payload:None };

	assert_eq!(
		KindOf::Fn(&Frame),
		Err(TransferError::Enum::UnsetPayload)
	);

	assert_eq!(
		Validate::Fn(&Frame, 1024),
		Err(TransferError::Enum::UnsetPayload)
	);
}
