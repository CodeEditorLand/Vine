//! # Vine::Multiplexer::Core::Multiplexer::Send::SendCancel: best-effort cancel
//!
//! ## Contract
//!
//! - `Fn(&self, <Identifier>)`: sends a cancel frame for `Identifier`, ignoring
//!   the delivery result.
//!
//! ## Limits
//!
//! - Best-effort; the caller already has a timeout or cancel outcome.

impl MultiplexerMultiplexer {
	/// Send a cancel frame for `Identifier`, ignoring the delivery result.
	pub(in crate::Multiplexer) async fn SendCancel(&self, Identifier: u64) {
		let _ = self.Cancel(Identifier).await;
	}
}

use super::super::MultiplexerMultiplexer;
