//! # Vine::Multiplexer::Test::Decode::AnErrorOnlyResponseKeepsTheRemoteError: an error-only response keeps the remote error

#[test]
fn Fn() {

	assert_eq!(
		DecodeResponse(ErrorResponse(1, -32601, "no such method")),

		Err(Delivery::RemoteRefused {
			Code:-32601,
			Message:"no such method".to_string(),
		})
	);
}

use super::super::{
	super::Support::DecodeResponse::Fn as DecodeResponse,
	Support::ErrorResponse::Fn as ErrorResponse,
};

use crate::Error::Delivery::ErrorDelivery as Delivery;
