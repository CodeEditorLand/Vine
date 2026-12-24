//! # Vine::Multiplexer::Test::Decode::AStreamClosureIsNotARemoteRefusal: a stream closure is not a remote refusal

use super::super::super::Codes;

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;

use super::super::Support::ErrorResponse::Fn as ErrorResponse;

use crate::Error::Delivery::Enum as Delivery;

#[test]
fn Fn() {
	assert_eq!(
		DecodeResponse(ErrorResponse(1, Codes::CodeStreamClosed::Const, "stream closed")),
		Err(Delivery::StreamClosed("stream closed".to_string()))
	);

	assert_eq!(
		DecodeResponse(ErrorResponse(1, Codes::CodeLocalClose::Const, "closed locally")),
		Err(Delivery::StreamClosed("closed locally".to_string()))
	);
}
