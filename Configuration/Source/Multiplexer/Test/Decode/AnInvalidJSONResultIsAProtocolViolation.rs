//! # Vine::Multiplexer::Test::Decode::AnInvalidJSONResultIsAProtocolViolation: an invalid JSON result is a protocol violation

#[test]
fn Fn() {
	assert!(matches!(
		DecodeResponse(GenericResponse {
			error: None,

			request_identifier: 1,

			result: vec![0xFF, 0xFE],
		}),
		Err(Delivery::ProtocolViolation(_))
	));
}

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;
use crate::{
	Error::Delivery::ErrorDelivery as Delivery,
	Generated::GenericResponse,
};
