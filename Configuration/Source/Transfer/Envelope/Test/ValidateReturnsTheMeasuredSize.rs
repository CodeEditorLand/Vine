//! # Vine::Transfer::Envelope::Test::ValidateReturnsTheMeasuredSize: `Validate::Fn` returns the payload kind and the measured encoded size

/// `Validate::Fn` returns the payload kind and the measured encoded size.
#[test]
fn Fn() {
	let Frame = Notification("m", vec![1, 2, 3]);

	let (Kind, Actual) = Validate::Fn(&Frame, 1024).expect("fits");

	assert_eq!(Kind, PayloadKind::Enum::Notification);

	assert_eq!(Actual, Frame.encoded_len());
}

use prost::Message;

use super::super::PayloadKind;

use super::super::Validate;

use super::Support::Notification::Fn as Notification;
