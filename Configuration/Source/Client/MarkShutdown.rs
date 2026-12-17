//! # Client::MarkShutdown: mark the client shutting down
//!
//! ## What this is
//!
//! Flips the global Vine-client shutdown flag and, under the `multiplexer`
//! feature, closes every streaming multiplexer so inflight work settles with
//! an explicit `NotSent`/`StreamClosed` outcome before the sidecar exits.
//!
//! ## What it refuses
//!
//! - A notification after shutdown: returns
//!   `VineError::Delivery(NotSent("client is shutting down"))` rather than a
//!   silent success.

use crate::Client::Shared;

/// Flip the global Vine-client shutdown flag and close every multiplexer.
pub fn Fn() {

	Shared::Shutdown::Store::Fn(true);

	#[cfg(feature = "multiplexer")]
	crate::Multiplexer::Multiplexer::CloseAll();
}
