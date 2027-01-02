//! # Vine::Multiplexer::State::Pending::IsEmpty: emptiness predicate
//!
//! ## Contract
//!
//! - `Fn(&self) -> bool`: true when no request is waiting.
//!
//! ## Limits
//!
//! - Reads the map directly.

impl MultiplexerPending {
	/// True when no request is waiting.
	pub fn IsEmpty(&self) -> bool { self.Map.is_empty() }
}

use super::MultiplexerPending;
