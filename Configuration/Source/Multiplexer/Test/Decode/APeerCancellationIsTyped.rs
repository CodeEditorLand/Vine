//! # Vine::Multiplexer::Test::Decode::APeerCancellationIsTyped: a peer cancellation is typed

use super::super::super::Codes;

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;

use super::super::Support::ErrorResponse::Fn as ErrorResponse;

use crate::Error::Delivery::Enum as Delivery;

#[test]
fn Fn() {
	assert_eq!(
		DecodeResponse(ErrorResponse(1, Codes::CodeCanceled::Const, "cancelled by peer")),
		Err(Delivery::RemoteCancelled)
	);
}
