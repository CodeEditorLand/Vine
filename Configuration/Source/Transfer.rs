//! # Vine::Transfer
//!
//! Declared representation transfers between the wire and the semantic values
//! Vine carries. A transfer record states what the schema can represent, what
//! it cannot, and which unit or precision obligation applies - it is a
//! declaration, not a second DTO and not a codec.
//!
//! - [`Uint64`] - canonical decimal strings for values JavaScript cannot hold.
//! - [`Envelope`] - payload presence, method length and whole-message size.
//! - [`Stat`] - the `StatResponse` field/unit/loss record.
//! - [`Bytes`] - arbitrary binary content round-tripped through the codec.

pub mod Bytes;

pub mod Envelope;

pub mod Stat;

pub mod Uint64;

use thiserror::Error;

/// A representation transfer refused its input.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransferError {
	/// A `uint64` was not written as canonical decimal.
	#[error("'{0}' is not canonical decimal for a uint64")]
	NotCanonical(String),

	/// A decimal string does not fit a `uint64`.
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
