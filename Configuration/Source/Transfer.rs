//! # Vine::Transfer: declared representation transfers
//!
//! ## What this is
//!
//! Declared transfers between the wire and the semantic values Vine carries
//! (`Uint64` canonical decimal strings, `Envelope` payload/length/size,
//! `Stat` field/unit/loss record, `Bytes` round-trip), plus `TransferError`
//! naming what a transfer refused.
//!
//! ## What it refuses
//!
//! - Non-canonical or overflowing `uint64` strings, a `uint64` above 2^53-1
//!   sent as a JSON number, an envelope without a payload arm, and a
//!   whole-message size over the admitted ceiling: each is a named
//!   `TransferError` variant.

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
