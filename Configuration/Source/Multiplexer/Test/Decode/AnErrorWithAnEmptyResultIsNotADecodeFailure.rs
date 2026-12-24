//! # Vine::Multiplexer::Test::Decode::AnErrorWithAnEmptyResultIsNotADecodeFailure: an error with an empty result is not a decode failure

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;

use super::super::Support::ErrorResponse::Fn as ErrorResponse;

use crate::Error::Delivery::Enum as Delivery;

#[test]
fn Fn() {
	assert!(!matches!(
		DecodeResponse(ErrorResponse(1, 3, "bad arguments")),
		Err(Delivery::ProtocolViolation(_))
	));
}
