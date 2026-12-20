//! # Vine::Transfer: declared representation transfers
//!
//! ## Contract
//!
//! - Declares the transfer modules `Bytes`, `Envelope`, `Stat`, and `Uint64`.
//! - `TransferError`: names why a representation transfer refused its input:
//!   non-canonical or overflowing `uint64`, an unsafe JSON number, an unset
//!   envelope payload, an oversized whole message, an invalid method length, or
//!   a codec failure.
//! - Refuses invalid transfers: each condition maps to a named `TransferError`
//!   variant (mechanism: `Result` and the `thiserror` enum).
//!
//! ## Limits
//!
//! - Declares the transfer modules and owns the shared error enum; each child
//!   owns its checks.
//! - Does not implement a transfer itself.

pub mod Bytes;

pub mod Envelope;

pub mod Stat;

pub mod Uint64;

use thiserror::Error;

/// A representation transfer refused its input.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransferError {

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
	WholeMessageTooLarge { Actual:usize, Max:usize },

	/// A method name is empty or too long, measured in bytes.
	#[error("method name must be 1..=128 bytes, got {0}")]
	MethodLength(usize),

	/// A protobuf message could not be encoded or decoded.
	#[error("codec failure: {0}")]
	Codec(String),
}
