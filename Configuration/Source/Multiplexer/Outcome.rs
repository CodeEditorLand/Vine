//! # Vine::Multiplexer::State::Outcome: which branch of the response wait won
//!
//! ## Contract
//!
//! - `MultiplexerOutcomeEnum`: `Response` (a response arrived, or the pending
//!   sender was dropped), `TimedOut` (the absolute deadline elapsed) or
//!   `Canceled` (the caller's cancel signal fired).
//!
//! ## Limits
//!
//! - A classification only.

/// Which branch of the response wait won in `Request`.
pub(in crate::Multiplexer) enum MultiplexerOutcomeEnum {
	/// A response arrived, or the pending sender was dropped.
	Response(Result<GenericResponse, oneshot::error::RecvError>),

	/// The absolute deadline elapsed.
	TimedOut,

	/// The caller's cancel signal fired.
	Canceled,
}

use tokio::sync::oneshot;

use crate::Generated::GenericResponse;
