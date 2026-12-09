//! Flip the global Vine-client shutdown flag and close every streaming
//! multiplexer. Embedders call this immediately before SIGKILL'ing the sidecar
//! so inflight work settles with an explicit `NotSent`/`StreamClosed` outcome
//! instead of logging a `Connection refused` error.
//!
//! A notification attempted after this point returns
//! `VineError::Delivery(NotSent("client is shutting down"))`; it no longer
//! claims a silent success.

use crate::Client::Shared;

/// Flip the global Vine-client shutdown flag and close every multiplexer.
pub fn Fn() {
	Shared::Shutdown::Store::Fn(true);

	#[cfg(feature = "multiplexer")]
	crate::Multiplexer::Multiplexer::CloseAll();
}
