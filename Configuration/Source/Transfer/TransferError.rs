//! # Vine::Transfer::TransferError: representation-transfer refusals
//!
//! ## Contract
//!
//! - `TransferTransferError`: names why a representation transfer refused its
//!   input: non-canonical or overflowing `uint64`, an unsafe JSON number, an
//!   unset envelope payload, an oversized whole message, an invalid method
//!   length, or a codec failure.
//! - Refuses invalid transfers: each condition maps to a named
//!   `TransferTransferError` variant (mechanism: `Result` and the `thiserror`
//!   enum).
//!
//! ## Limits
//!
//! - A data enum only; each transfer module owns its checks.

/// A representation transfer refused its input.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransferTransferError {
	/// A value is not canonical decimal for a `uint64`, or is an unsupported
	/// JSON shape.
	#[error("'{0}' is not canonical decimal for a uint64")]
	NotCanonical(String),

	/// Text exceeds 20 bytes or a decimal string does not fit a `uint64`.
	#[error("'{0}' does not fit in a uint64")]
	Overflow(String),

	/// A value was supplied as a JSON number where exactness requires a string.
	#[error("uint64 {0} is above 2^53-1 and must be a decimal string")]
	RequiresString(u64),

	/// The envelope carries no `payload` arm.
	#[error("envelope has no payload")]
	UnsetPayload,

	/// The encoded envelope is larger than the admitted ceiling.
	#[error("envelope is {Actual} bytes, over the {Max} byte limit")]
	WholeMessageTooLarge { Actual: usize, Max: usize },

	/// A method name is empty or too long, measured in bytes.
	#[error("method name must be 1..=128 bytes, got {0}")]
	MethodLength(usize),

	/// A protobuf message could not be encoded or decoded.
	#[error("codec failure: {0}")]
	Codec(String),
}

use thiserror::Error;
