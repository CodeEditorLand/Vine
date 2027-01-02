//! # Vine::Multiplexer::Core::Support::DecodeResponse: classify one response
//!
//! ## Contract
//!
//! - `Fn(<Response>) -> Result<Value, Delivery>`: classifies one response
//!   envelope; the error arm is read first so an error-only response with an
//!   empty result is not a JSON decode failure.
//!
//! ## Limits
//!
//! - Returns `Value::Null` for an empty successful result.

/// Classify one response envelope.
///
/// The error arm is read first: an error-only response with empty result must
/// not become a JSON decode failure that loses the structured remote error.
pub(in crate::Multiplexer) fn Fn(
	Response: GenericResponse,
) -> Result<Value, Delivery> {
	match Response.error {
		Some(Error) => {
			return Err(match Error.code {
				Codes::CodeCanceled::Const => Delivery::RemoteCancelled,

				Codes::CodeStreamClosed::Const
				| Codes::CodeLocalClose::Const => Delivery::StreamClosed(Error.message),

				Code => {
					Delivery::RemoteRefused { Code, Message: Error.message }
				},
			});
		},

		None => {},
	}

	if Response.result.is_empty() {
		return Store::Foundation::State::Discard::Acks::Ack_With::Fn::<Delivery>(
			Store::Foundation::State::Discard::Acks::Reason::DiscardReasonRow::New(
				"Vine:DecodeResponse:EmptyResult",
			),
		);
	}

	serde_json::from_slice::<Value>(&Response.result).map_err(|Error| {
		Delivery::ProtocolViolation(format!("result is not JSON: {}", Error))
	})
}

use serde_json::Value;

use crate::{
	Error::Delivery::ErrorDelivery as Delivery,
	Generated::GenericResponse,
	Multiplexer::Core::Codes,
};
