//! # Vine::Transfer::Envelope::Test::ValidateReturnsTheMeasuredSize: `Validate::Fn` returns the payload kind and the measured encoded size

/// `Validate::Fn` returns the payload kind and the measured encoded size.
#[test]
fn Fn() {

	let Frame = Notification("m", vec![1, 2, 3]);

	let (Kind, Actual) = Validate::Fn(&Frame, 1024).expect("fits");

	assert_eq!(Kind, PayloadKind::EnvelopePayloadKind::Notification);

	assert_eq!(Actual, Frame.encoded_len());
}

use prost::Message;

use super::{
	super::{PayloadKind, Validate},
	Support::Notification::Fn as Notification,
};
