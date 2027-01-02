//! # Vine::Multiplexer::Core::Multiplexer::Lifecycle::IsClosed: closed predicate
//!
//! ## Contract
//!
//! - `Fn(&self) -> bool`: true when the multiplexed stream has been closed by
//!   the remote side-car or shut down locally.
//!
//! ## Limits
//!
//! - Reads the shared flag only.

impl MultiplexerMultiplexer {
	/// Check whether the multiplexed stream has been closed by the remote
	/// side-car (or shut down locally). `true` means no further I/O will be
	/// attempted on this channel.
	pub fn IsClosed(&self) -> bool { self.Closed.load(Ordering::Acquire) }
}

use std::sync::atomic::Ordering;

use super::super::MultiplexerMultiplexer;
