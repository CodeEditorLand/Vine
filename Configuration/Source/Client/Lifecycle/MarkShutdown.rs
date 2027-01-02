//! # Client::Lifecycle::MarkShutdown: mark the client shutting down
//!
//! ## Contract
//!
//! - `Fn()`: stores `true` in `Client::State::Shared::Shutdown::Const` and, under the
//!   `multiplexer` feature, calls `Multiplexer::Core::Multiplexer::Lifecycle::CloseAll`, which fails pending
//!   requests locally and deregisters each multiplexer.
//! - `MUST` make later `SendNotification` and `SendRequest` calls fail: they
//!   read `IsShuttingDown::Fn()` first and return
//!   `VineError::Delivery(NotSent)` or `VineError::ClientNotConnected`.
//!
//! ## Limits
//!
//! - Does not wait for in-flight unary calls to finish and does not clear or
//!   reset the flag.

/// Flip the global Vine-client shutdown flag and close every multiplexer.
pub fn Fn() {
	Shared::Shutdown::Store::Fn(true);

	#[cfg(feature = "multiplexer")]
	crate::Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::CloseAll();
}

use crate::Client::State::Shared;
