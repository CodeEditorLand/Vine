//! # Vine::Multiplexer::Test::Decode::APeerCancellationIsTyped: a peer cancellation is typed

#[test]
fn Fn() {

	assert_eq!(
		DecodeResponse(ErrorResponse(
			1,

			Codes::CodeCanceled::Const,

			"cancelled by peer"
		)),

		Err(Delivery::RemoteCancelled)
	);
}

use super::super::{
	super::{Codes, Support::DecodeResponse::Fn as DecodeResponse},
	Support::ErrorResponse::Fn as ErrorResponse,
};

use crate::Error::Delivery::ErrorDelivery as Delivery;
