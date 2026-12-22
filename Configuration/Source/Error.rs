//! # Vine::Error: structured error types
//!
//! ## Contract
//!
//! - `VineError`: the canonical structured error enum for every fallible Vine
//!   operation - connection, RPC, serialization, transport and internal
//!   categories.
//! - `Delivery`: the typed transport outcome of one attempt;
//!   `IsSafeToFallback() -> bool` is `true` only for `NotAdmitted` and
//!   `NotSent`.
//! - `VineError::IsRecoverable(&self) -> bool`: `true` for `RequestTimeout`,
//!   `ConnectionFailed`, `ConnectionLost` and `TonicTransportError`.
//! - `VineError::ToTonicStatus(&self) -> tonic::Status`: maps each variant to a
//!   gRPC code; `Delivery` is mapped by its own variant.
//! - `Result<T>`: alias for `std::result::Result<T, VineError>`.
//!
//! ## Limits
//!
//! - Nothing at this level: it is the error type itself; every fallible Vine
//!   operation returns it.
//!
//! Because: collapsing a remote application error, a local codec failure and an
//! unknown outcome into one string made the streaming path fall back to unary
//! after a request that had already executed.

use std::{
	net::AddrParseError,
	sync::{MutexGuard, PoisonError},
};

use http::uri::InvalidUri;

use thiserror::Error;

pub mod Classification {
	//! # Vine::Error::Classification: is this failure the connection, or the
	//! call?
	//!
	//! ## Contract
	//!
	//! - `Of(<Status>) -> Class`: reads the gRPC code; `Unavailable` is
	//!   `Class::Transport`, every other code is `Class::Application`.
	//! - `IsTransportFailure(<Status>) -> bool`: `true` only when `Of` returns
	//!   `Class::Transport`.
	//! - `MUST NOT` guess from the message text.
	//!
	//! ## Limits
	//!
	//! - Does not inspect the message, the endpoint or call history; the code
	//!   is the only input.
	//!
	//! Because: `RecordSideCarFailure` counted every status as a connection
	//! failure, so an `InvalidArgument` or a `PermissionDenied` from a healthy
	//! peer could evict the client after ten calls; only `Unavailable` says the
	//! transport is not carrying calls.

	/// What a status is evidence about.
	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
	pub enum Class {
		/// The transport is not carrying calls (`Unavailable`).
		Transport,

		/// The peer answered and refused the call.
		Application,
	}

	/// Classify a status by its gRPC code.
	pub fn Of(Status:&tonic::Status) -> Class {
		match Status.code() {
			tonic::Code::Unavailable => Class::Transport,

			_ => Class::Application,
		}
	}

	/// True only when the status is transport-level evidence.
	pub fn IsTransportFailure(Status:&tonic::Status) -> bool {
		Of(Status) == Class::Transport
	}

	#[cfg(test)]
	mod Tests {
		use super::*;

		#[test]
		fn UnavailableIsTheTransport() {
			assert_eq!(
				Class::Transport,

				Of(&tonic::Status::unavailable("down"))
			);
		}

		#[test]
		fn AnApplicationRefusalIsNotAConnectionFailure() {
			for Status in [
				tonic::Status::invalid_argument("bad"),

				tonic::Status::permission_denied("no"),

				tonic::Status::not_found("missing"),

				tonic::Status::cancelled("stopped"),

				tonic::Status::deadline_exceeded("late"),

				tonic::Status::internal("bug"),

				tonic::Status::resource_exhausted("full"),

				tonic::Status::unknown("?"),
			] {
				assert_eq!(
					Class::Application,

					Of(&Status),

					"{:?}",

					Status.code()
				);

				assert!(!IsTransportFailure(&Status));
			}
		}
	}
}

/// The transport outcome of one attempt.
///
/// A remote application error, a local codec failure and an unknown outcome are
/// different facts. Collapsing them into one string is what made the streaming
/// path fall back to unary after a request that had already executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {

	/// Refused before the frame reached the queue: nothing was sent.
	NotAdmitted(String),

	/// The frame could not be enqueued or serialised: nothing was sent.
	NotSent(String),

	/// The peer returned a structured application error.
	RemoteRefused { Code:i32, Message:String },

	/// The peer cancelled the operation.
	RemoteCancelled,

	/// The deadline elapsed after the frame was sent. The outcome is unknown.
	Timeout { Milliseconds:u64 },

	/// The caller cancelled before the frame was sent.
	CanceledBeforeSend,

	/// The caller cancelled after the frame was sent. The outcome is unknown.
	CanceledAfterSend,

	/// The peer's response violated the envelope contract.
	ProtocolViolation(String),

	/// The stream or the response channel closed. The outcome is unknown.
	StreamClosed(String),
}

impl Delivery {

	/// True only when no frame could have reached the peer.
	///
	/// A caller may retry on another transport in exactly this case. Every
	/// other outcome is either a terminal application result or ambiguous, and
	/// replaying an ambiguous mutation is never safe.
	pub fn IsSafeToFallback(&self) -> bool {
		matches!(self, Delivery::NotAdmitted(_) | Delivery::NotSent(_))
	}
}

impl std::fmt::Display for Delivery {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Delivery::NotAdmitted(Reason) => {
				write!(Formatter, "not admitted: {}", Reason)
			},

			Delivery::NotSent(Reason) => {
				write!(Formatter, "not sent: {}", Reason)
			},

			Delivery::RemoteRefused { Code, Message } => {
				write!(
					Formatter,

					"remote error: code={} message={}",

					Code, Message
				)
			},

			Delivery::RemoteCancelled => write!(Formatter, "cancelled by peer"),

			Delivery::Timeout { Milliseconds } => {
				write!(
					Formatter,

					"deadline of {}ms elapsed with the outcome unknown",

					Milliseconds
				)
			},

			Delivery::CanceledBeforeSend => {
				write!(Formatter, "cancelled before send")
			},

			Delivery::CanceledAfterSend => {
				write!(Formatter, "cancelled after send; outcome unknown")
			},

			Delivery::ProtocolViolation(Detail) => {
				write!(Formatter, "protocol violation: {}", Detail)
			},

			Delivery::StreamClosed(Detail) => {
				write!(Formatter, "stream closed: {}", Detail)
			},
		}
	}
}

/// A comprehensive error enum for the Vine IPC layer.
///
/// Each variant carries detailed context so callers can choose between retry,
/// fallback, and surface-to-user strategies.
#[derive(Debug, Error)]
pub enum VineError {

	/// A gRPC client channel for the specified sidecar could not be found or
	/// is not ready in the connection pool.
	#[error("SideCar '{0}' not found or its gRPC client channel is not ready.")]
	ClientNotConnected(String),

	/// Failed to establish a connection to the specified sidecar.
	#[error(
		"Failed to connect to sidecar '{SideCarIdentifier}' at '{Address}': \
		 {Reason}"
	)]
	ConnectionFailed { SideCarIdentifier:String, Address:String, Reason:String },

	/// An established connection to the sidecar was lost.
	#[error("Connection to sidecar '{0}' was lost")]
	ConnectionLost(String),

	/// An RPC call to a sidecar failed with a specific gRPC status.
	#[error("gRPC call failed: {0}")]
	RPCError(String),

	/// A request did not receive a response within the configured timeout.
	#[error(
		"Request to sidecar '{SideCarIdentifier}' (method: '{MethodName}') \
		 timed out after {TimeoutMilliseconds}ms"
	)]
	RequestTimeout {
		SideCarIdentifier:String,

		MethodName:String,

		TimeoutMilliseconds:u64,
	},

	/// A request was explicitly cancelled before completion.
	#[error(
		"Request to sidecar '{SideCarIdentifier}' (method: '{MethodName}') \
		 was canceled"
	)]
	RequestCanceled { SideCarIdentifier:String, MethodName:String },

	/// The attempt ended with a typed transport outcome. See [`Delivery`].
	#[error("{0}")]
	Delivery(Delivery),

	/// An error occurred while serializing or deserializing a JSON payload.
	#[error("JSON serialization error for gRPC payload: {0}")]
	SerializationError(#[from] serde_json::Error),

	/// Message exceeded the maximum allowed size.
	#[error(
		"Message size {ActualSize} bytes exceeds maximum allowed size \
		 {MaxSize} bytes"
	)]
	MessageTooLarge { ActualSize:usize, MaxSize:usize },

	/// Message format validation failed.
	#[error("Invalid message format: {0}")]
	InvalidMessageFormat(String),

	/// A low-level error occurred in the `tonic` gRPC transport layer.
	#[error("Tonic transport error: {0}")]
	TonicTransportError(#[from] tonic::transport::Error),

	/// A shared state mutex was "poisoned," indicating a panic in another
	/// thread while holding the lock.
	#[error("Internal state lock poisoned: {0}")]
	InternalLockError(String),

	/// Invalid internal state detected - the system reached an unexpected
	/// state that should never happen during normal operation.
	#[error("Invalid internal state detected: {0}")]
	InvalidState(String),

	/// An error occurred from an invalid URI.
	#[error("Invalid URI: {0}")]
	InvalidURI(#[from] InvalidUri),

	/// An error occurred while parsing a socket address.
	#[error("Invalid Socket Address: {0}")]
	AddressParseError(#[from] AddrParseError),
}

impl VineError {
	/// Returns `true` when the error category is recoverable via a retry.
	///
	/// Recoverable variants include timeouts, connection failures,
	/// connection loss, and tonic transport errors. All other variants
	/// return `false`, indicating the caller should fall back or
	/// surface the error rather than retrying.
	///
	/// ## Returns
	///
	/// `true` for [`RequestTimeout`](VineError::RequestTimeout),
	/// [`ConnectionFailed`](VineError::ConnectionFailed),
	/// [`ConnectionLost`](VineError::ConnectionLost), and
	/// [`TonicTransportError`](VineError::TonicTransportError).
	pub fn IsRecoverable(&self) -> bool {
		matches!(
			self,
			Self::RequestTimeout { .. }
				| Self::ConnectionFailed { .. }
				| Self::ConnectionLost(_)
				| Self::TonicTransportError(_)
		)
	}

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
					Delivery::Timeout { .. } => {
						tonic::Status::deadline_exceeded(self.to_string())
					},

					Delivery::RemoteCancelled
					| Delivery::CanceledBeforeSend
					| Delivery::CanceledAfterSend => {
						tonic::Status::cancelled(self.to_string())
					},

					Delivery::RemoteRefused { .. } => {
						tonic::Status::unknown(self.to_string())
					},

					Delivery::NotAdmitted(_) | Delivery::NotSent(_) => {
						tonic::Status::unavailable(self.to_string())
					},

					Delivery::ProtocolViolation(_) => {
						tonic::Status::internal(self.to_string())
					},

					Delivery::StreamClosed(_) => {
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

impl<T> From<PoisonError<MutexGuard<'_, T>>> for VineError {
	fn from(Error:PoisonError<MutexGuard<'_, T>>) -> Self {
		VineError::InternalLockError(format!(
			"Shared state lock poisoned: {}",
			Error
		))
	}
}

impl From<tonic::Status> for VineError {
	fn from(Status:tonic::Status) -> Self {
		match Status.code() {
			tonic::Code::DeadlineExceeded => {
				VineError::RPCError(format!("Timeout: {}", Status.message()))
			},

			tonic::Code::NotFound => {
				VineError::ClientNotConnected(Status.message().to_string())
			},

			tonic::Code::AlreadyExists
			| tonic::Code::InvalidArgument
			| tonic::Code::OutOfRange => {
				VineError::InvalidMessageFormat(Status.message().to_string())
			},

			tonic::Code::FailedPrecondition | tonic::Code::Aborted => {
				VineError::ConnectionLost(Status.message().to_string())
			},

			tonic::Code::ResourceExhausted => {
				VineError::MessageTooLarge {
					ActualSize:0,

					MaxSize:4 * 1024 * 1024,
				}
			},

			tonic::Code::Cancelled => {
				VineError::RequestCanceled {
					MethodName:"unknown".to_string(),

					SideCarIdentifier:"unknown".to_string(),
				}
			},

			tonic::Code::Unavailable => {
				VineError::ConnectionFailed {
					Address:"unknown".to_string(),

					Reason:Status.message().to_string(),

					SideCarIdentifier:"unknown".to_string(),
				}
			},

			_ => VineError::RPCError(Status.to_string()),
		}
	}
}

/// Convenience `Result` alias for Vine operations.
///
/// Shortens `Result<T, VineError>` throughout the crate and for consumers.
pub type Result<T> = std::result::Result<T, VineError>;
