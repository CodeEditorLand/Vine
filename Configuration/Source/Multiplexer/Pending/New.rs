//! # Vine::Multiplexer::State::Pending::New: create the correlation map
//!
//! ## Contract
//!
//! - `Fn(<Limit>) -> Arc<Struct>`: creates a map that admits at most `Limit`
//!   live entries.
//!
//! ## Limits
//!
//! - Does not preallocate; the map grows with live requests up to `Limit`.

impl MultiplexerPending {
	/// Create a map that admits at most `Limit` live entries.
	pub fn New(Limit: usize) -> Arc<Self> {
		Arc::new(Self {
			Limit,
			Map: BBTreeMap::new(),
			Used: AtomicUsize::new(0),
		})
	}
}

use std::sync::{Arc, atomic::AtomicUsize};

use bbtree::BBTreeMap;

use super::MultiplexerPending;
