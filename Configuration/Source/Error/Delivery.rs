//! # Vine::Error::Delivery: the transport outcome of one attempt
//!
//! ## Contract
//!
//! - `ErrorDelivery`: the typed transport outcome of one attempt.
//! - `IsSafeToFallback`: `true` only when no frame could have reached the peer.
//! - `ImplDisplay`: each variant owns its message.
//!
//! ## Limits
//!
//! - A value type only; `VineError::ErrorVineError::ToTonicStatus` maps its
//!   variants to gRPC codes.

/// The transport outcome of one attempt.
///
/// A remote application error, a local codec failure and an unknown outcome are
/// different facts. Collapsing them into one string is what made the streaming
/// path fall back to unary after a request that had already executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDelivery {
	/// Refused before the frame reached the queue: nothing was sent.
	NotAdmitted(String),

	/// The frame could not be enqueued or serialised: nothing was sent.
	NotSent(String),

	/// The peer returned a structured application error.
	RemoteRefused { Code: i32, Message: String },

	/// The peer cancelled the operation.
	RemoteCancelled,

	/// The deadline elapsed after the frame was sent. The outcome is unknown.
	Timeout { Milliseconds: u64 },

	/// The caller cancelled before the frame was sent.
	CanceledBeforeSend,

	/// The caller cancelled after the frame was sent. The outcome is unknown.
	CanceledAfterSend,

	/// The peer's response violated the envelope contract.
	ProtocolViolation(String),

	/// The stream or the response channel closed. The outcome is unknown.
	StreamClosed(String),
}

pub mod ImplDisplay;

pub mod IsSafeToFallback;
