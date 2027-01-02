//! # Vine::Multiplexer::State::Pending::Len: count live entries
//!
//! ## Contract
//!
//! - `Fn(&self) -> usize`: counts the live entries by scanning the map.
//!
//! ## Limits
//!
//! - A diagnostic, not a snapshot taken under the counter.

impl MultiplexerPending {
	/// The number of live entries.
	pub fn Len(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.Map.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

use super::MultiplexerPending;
