//! # Vine::Multiplexer::Test::Decode::AnErrorWithAnEmptyResultIsNotADecodeFailure: an error with an empty result is not a decode failure

#[test]
fn Fn() {
	assert!(!matches!(
		DecodeResponse(ErrorResponse(1, 3, "bad arguments")),
		Err(Delivery::ProtocolViolation(_))
	));
}

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;

use super::super::Support::ErrorResponse::Fn as ErrorResponse;

use crate::Error::Delivery::Enum as Delivery;
