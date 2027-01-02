//! # Vine::Multiplexer::Core::Multiplexer::Access::PendingCount: waiting requests
//!
//! ## Contract
//!
//! - `Fn(&self) -> usize`: the number of requests currently waiting for a
//!   response.
//!
//! ## Limits
//!
//! - A diagnostic; counts the pending map by scan.

impl MultiplexerMultiplexer {
	/// The number of requests currently waiting for a response.
	pub fn PendingCount(&self) -> usize { self.Pending.Len() }
}

use super::super::MultiplexerMultiplexer;
