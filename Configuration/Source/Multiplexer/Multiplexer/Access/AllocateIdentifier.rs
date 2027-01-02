//! # Vine::Multiplexer::Core::Multiplexer::Access::AllocateIdentifier: correlation ids
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<u64>`: allocates the next correlation identifier,
//!   refusing exhaustion instead of wrapping onto a live request.
//!
//! ## Limits
//!
//! - Never returns `0`; `u64::MAX` is refused.

impl MultiplexerMultiplexer {
	/// Allocate the next correlation identifier, refusing exhaustion instead of
	/// wrapping onto a live request.
	pub(in crate::Multiplexer) fn AllocateIdentifier(&self) -> Option<u64> {
		let mut Current = self.NextRequestIdentifier.load(Ordering::Acquire);

		loop {
			if Current == u64::MAX {
				return None;
			}

			match self.NextRequestIdentifier.compare_exchange_weak(
				Current,
				Current + 1,
				Ordering::AcqRel,
				Ordering::Acquire,
			) {
				Ok(_) => return Some(Current),

				Err(Observed) => Current = Observed,
			}
		}
	}
}

use std::sync::atomic::Ordering;

use super::super::MultiplexerMultiplexer;
