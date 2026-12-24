//! # Client::Dispatch::SendRequest: send a request and await the reply
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <TimeoutMilliseconds>)`
//!   returns `Result<Value, VineError>`: delegates to `Cancellable::Fn` with a
//!   never-fired watch receiver; `0` milliseconds selects
//!   `Client::State::Shared::Limits::Default::Const`.
//! - `Cancellable::Fn` validates the method name and message size, prefers the
//!   streaming multiplexer under `multiplexer` with `LAND_VINE_STREAMING=1`,
//!   falls back to unary only for `Delivery::NotAdmitted` / `NotSent`, bounds
//!   the call with a per-call deadline, and updates per-connection metadata.
//! - `MUST` match the response `request_identifier` to the request and read the
//!   error arm before the result bytes.
//! - Refuses a send after `MarkShutdown` with `VineError::ClientNotConnected`,
//!   a method name outside 1..=128 bytes, an oversized payload with
//!   `VineError::MessageTooLarge`, a timeout with `VineError::RequestTimeout`,
//!   a cancellation with `VineError::RequestCanceled`, a mismatched id or
//!   non-JSON result with `Delivery::ProtocolViolation`, and a remote error
//!   with `Delivery::RemoteRefused` (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not retry a stream error that may have executed, and `Fn` cannot be
//!   cancelled once started.
//!
//! Implementation detail: `NeverCancelled` is read by `Fn` alone - it hands
//! back a receiver whose sender is never dropped, so the plain call cannot be
//! cancelled - and so it lives here rather than at its own address.

use serde_json::Value;

use crate::{
	Client::Dispatch::Cancellable,
	Error::VineError::Enum as VineError,
};

pub mod Cancellable;

mod NeverCancelled;

/// Send a request and await its reply; `0` milliseconds selects
/// `Client::State::Shared::Limits::Default::Const`.
///
/// # Errors
///
/// Returns the error of `Cancellable::Fn`; this call cannot be cancelled.
pub async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, VineError> {
	Cancellable::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
		NeverCancelled::Fn(),
	)
	.await
}
