//! # Vine::Error::VineError::ToTonicStatus: gRPC status mapping
//!
//! ## Contract
//!
//! - `Fn(&self) -> tonic::Status`: maps each variant to a gRPC code; `Delivery`
//!   is mapped by its inner variant: `Timeout` -> `DeadlineExceeded`,
//!   `RemoteCancelled` / `CanceledBeforeSend` / `CanceledAfterSend` ->
//!   `Cancelled`, `RemoteRefused` -> `Unknown`, `NotAdmitted` / `NotSent` ->
//!   `Unavailable`, `ProtocolViolation` -> `Internal`, `StreamClosed` ->
//!   `Aborted`.
//!
//! ## Limits
//!
//! - The message is the `Display` text of the error.

impl ErrorVineError {

	/// Maps the error to a `tonic::Status` for use as a gRPC error response.
	///
	/// Each `VineError` variant maps to an appropriate gRPC status code:
	///
	/// | Error variant | gRPC status |
	/// |---|---|
	/// | `RequestTimeout` | `DeadlineExceeded` |
	/// | `ClientNotConnected`, `ConnectionFailed` | `Unavailable` |
	/// | `SerializationError`, `InternalLockError`, `InvalidState` | `Internal` |
	/// | `MessageTooLarge` | `ResourceExhausted` |
	/// | `InvalidMessageFormat`, `InvalidURI`, `AddressParseError` | `InvalidArgument` |
	/// | `RequestCanceled` | `Cancelled` |
	/// | `RPCError` | `Unknown` |
	/// | `ConnectionLost` | `Aborted` |
	/// | `TonicTransportError` | `Unavailable` |
	/// | `Delivery` | by inner variant, see below |
	///
	/// `Delivery` is mapped by its inner variant: `Timeout` ->
	/// `DeadlineExceeded`, `RemoteCancelled` / `CanceledBeforeSend` /
	/// `CanceledAfterSend` -> `Cancelled`, `RemoteRefused` -> `Unknown`,
	/// `NotAdmitted` / `NotSent` -> `Unavailable`, `ProtocolViolation` ->
	/// `Internal`, `StreamClosed` -> `Aborted`.
	///
	/// ## Returns
	///
	/// A `tonic::Status` with code and message derived from the error variant.
	pub fn ToTonicStatus(&self) -> tonic::Status {
		match self {
			Self::RequestTimeout { .. } => {
				tonic::Status::deadline_exceeded(self.to_string())
			},

			Self::ClientNotConnected(_) | Self::ConnectionFailed { .. } => {
				tonic::Status::unavailable(self.to_string())
			},

			Self::SerializationError(_)

			| Self::InternalLockError(_)

			| Self::InvalidState(_) => tonic::Status::internal(self.to_string()),

			Self::MessageTooLarge { .. } => {
				tonic::Status::resource_exhausted(self.to_string())
			},

			Self::InvalidMessageFormat(_)

			| Self::InvalidURI(_)

			| Self::AddressParseError(_) => {
				tonic::Status::invalid_argument(self.to_string())
			},

			Self::RequestCanceled { .. } => {
				tonic::Status::cancelled(self.to_string())
			},

			Self::Delivery(Outcome) => {
				match Outcome {
					Delivery::ErrorDelivery::Timeout { .. } => {
						tonic::Status::deadline_exceeded(self.to_string())
					},

					Delivery::ErrorDelivery::RemoteCancelled
					| Delivery::ErrorDelivery::CanceledBeforeSend
					| Delivery::ErrorDelivery::CanceledAfterSend => {
						tonic::Status::cancelled(self.to_string())
					},

					Delivery::ErrorDelivery::RemoteRefused { .. } => {
						tonic::Status::unknown(self.to_string())
					},

					Delivery::ErrorDelivery::NotAdmitted(_)

					| Delivery::ErrorDelivery::NotSent(_) => {
						tonic::Status::unavailable(self.to_string())
					},

					Delivery::ErrorDelivery::ProtocolViolation(_) => {
						tonic::Status::internal(self.to_string())
					},

					Delivery::ErrorDelivery::StreamClosed(_) => {
						tonic::Status::aborted(self.to_string())
					},
				}
			},

			Self::RPCError(msg) => tonic::Status::unknown(msg.clone()),

			Self::ConnectionLost(_) => tonic::Status::aborted(self.to_string()),

			Self::TonicTransportError(_) => {
				tonic::Status::unavailable(self.to_string())
			},
		}
	}
}

use super::ErrorVineError;

use crate::Error::Delivery;
