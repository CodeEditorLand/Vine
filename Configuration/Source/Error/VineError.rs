//! # Vine::Error::VineError: the canonical structured error enum
//!
//! ## Contract
//!
//! - `ErrorVineError`: a comprehensive error enum for the Vine IPC layer; each
//!   variant carries detailed context so callers can choose between retry,
//!   fallback, and surface-to-user strategies.
//! - `IsRecoverable`: `true` for `RequestTimeout`, `ConnectionFailed`,
//!   `ConnectionLost` and `TonicTransportError`.
//! - `ToTonicStatus`: maps each variant to a gRPC code; `Delivery` is mapped by
//!   its own variant.
//! - `ImplFromPoisonError` / `ImplFromTonicStatus`: `From` conversions.
//!
//! ## Limits
//!
//! - A value type only; every fallible Vine operation returns it.

/// A comprehensive error enum for the Vine IPC layer.
///
/// Each variant carries detailed context so callers can choose between retry,
/// fallback, and surface-to-user strategies.
#[derive(Debug, Error)]
pub enum ErrorVineError {
	/// A gRPC client channel for the specified sidecar could not be found or
	/// is not ready in the connection pool.
	#[error("SideCar '{0}' not found or its gRPC client channel is not ready.")]
	ClientNotConnected(String),

	/// Failed to establish a connection to the specified sidecar.
	#[error(
		"Failed to connect to sidecar '{SideCarIdentifier}' at '{Address}': \
		 {Reason}"
	)]
	ConnectionFailed {
		SideCarIdentifier: String,
		Address: String,
		Reason: String,
	},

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
		SideCarIdentifier: String,

		MethodName: String,

		TimeoutMilliseconds: u64,
	},

	/// A request was explicitly cancelled before completion.
	#[error(
		"Request to sidecar '{SideCarIdentifier}' (method: '{MethodName}') \
		 was canceled"
	)]
	RequestCanceled { SideCarIdentifier: String, MethodName: String },

	/// The attempt ended with a typed transport outcome. See
	/// [`Delivery::ErrorDelivery`](super::Delivery::ErrorDelivery).
	#[error("{0}")]
	Delivery(Delivery::ErrorDelivery),

	/// An error occurred while serializing or deserializing a JSON payload.
	#[error("JSON serialization error for gRPC payload: {0}")]
	SerializationError(#[from] serde_json::Error),

	/// Message exceeded the maximum allowed size.
	#[error(
		"Message size {ActualSize} bytes exceeds maximum allowed size \
		 {MaxSize} bytes"
	)]
	MessageTooLarge { ActualSize: usize, MaxSize: usize },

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
	InvalidURI(#[from] http::uri::InvalidUri),

	/// An error occurred while parsing a socket address.
	#[error("Invalid Socket Address: {0}")]
	AddressParseError(#[from] std::net::AddrParseError),
}

pub mod ImplFromPoisonError;

pub mod ImplFromTonicStatus;

pub mod IsRecoverable;

pub mod ToTonicStatus;

use thiserror::Error;

use super::Delivery;
