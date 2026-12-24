//! # Vine::Error::VineError::ImplFromTonicStatus: gRPC status conversion
//!
//! ## Contract
//!
//! - Implements `From<tonic::Status>` for `VineError::Enum`, mapping each code
//!   to the matching variant (`DeadlineExceeded` -> `RPCError`, `NotFound` ->
//!   `ClientNotConnected`, `AlreadyExists`/`InvalidArgument`/`OutOfRange` ->
//!   `InvalidMessageFormat`, `FailedPrecondition`/`Aborted` -> `ConnectionLost`,
//!   `ResourceExhausted` -> `MessageTooLarge`, `Cancelled` ->
//!   `RequestCanceled`, `Unavailable` -> `ConnectionFailed`, otherwise
//!   `RPCError`).
//!
//! ## Limits
//!
//! - Uses `"unknown"` placeholders for identifiers the status does not carry.

impl From<tonic::Status> for Enum {
	fn from(Status:tonic::Status) -> Self {
		match Status.code() {
			tonic::Code::DeadlineExceeded => {
				Enum::RPCError(format!("Timeout: {}", Status.message()))
			},

			tonic::Code::NotFound => {
				Enum::ClientNotConnected(Status.message().to_string())
			},

			tonic::Code::AlreadyExists
			| tonic::Code::InvalidArgument
			| tonic::Code::OutOfRange => {
				Enum::InvalidMessageFormat(Status.message().to_string())
			},

			tonic::Code::FailedPrecondition | tonic::Code::Aborted => {
				Enum::ConnectionLost(Status.message().to_string())
			},

			tonic::Code::ResourceExhausted => {
				Enum::MessageTooLarge {
					ActualSize:0,

					MaxSize:4 * 1024 * 1024,
				}
			},

			tonic::Code::Cancelled => {
				Enum::RequestCanceled {
					MethodName:"unknown".to_string(),

					SideCarIdentifier:"unknown".to_string(),
				}
			},

			tonic::Code::Unavailable => {
				Enum::ConnectionFailed {
					Address:"unknown".to_string(),

					Reason:Status.message().to_string(),

					SideCarIdentifier:"unknown".to_string(),
				}
			},

			_ => Enum::RPCError(Status.to_string()),
		}
	}
}

use super::Enum;
