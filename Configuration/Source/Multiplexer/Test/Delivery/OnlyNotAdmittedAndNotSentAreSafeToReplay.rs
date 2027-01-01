//! # Vine::Multiplexer::Test::Delivery::OnlyNotAdmittedAndNotSentAreSafeToReplay: only `NotAdmitted` and `NotSent` are safe to replay

#[test]
fn Fn() {
	assert!(Delivery::NotAdmitted("full".into()).IsSafeToFallback());

	assert!(Delivery::NotSent("closed".into()).IsSafeToFallback());

	assert!(!Delivery::Timeout { Milliseconds: 1 }.IsSafeToFallback());

	assert!(
		!Delivery::RemoteRefused { Code: 1, Message: "x".into() }
			.IsSafeToFallback()
	);

	assert!(!Delivery::StreamClosed("gone".into()).IsSafeToFallback());

	assert!(!Delivery::CanceledAfterSend.IsSafeToFallback());
}

use crate::Error::Delivery::ErrorDelivery as Delivery;
