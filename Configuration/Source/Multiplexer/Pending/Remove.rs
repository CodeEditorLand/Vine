//! # Vine::Multiplexer::State::Pending::Remove: remove one pending entry
//!
//! ## Contract
//!
//! - `Fn(&self, <Identifier>) -> Option<Sender>`: removes and returns the
//!   sender for `Identifier`, decrementing the counter only when one was
//!   present.
//!
//! ## Limits
//!
//! - The only place the counter is decremented.

impl MultiplexerPending {
	/// Remove and return the sender for `Identifier`.
	pub fn Remove(
		&self,

		Identifier: u64,
	) -> Option<oneshot::Sender<GenericResponse>> {
		let Sender = self.Map.remove(&Identifier);

		if Sender.is_some() {
			self.Used.fetch_sub(1, Ordering::AcqRel);
		}

		Sender
	}
}

use std::sync::atomic::Ordering;

use tokio::sync::oneshot;

use crate::Generated::GenericResponse;
use super::MultiplexerPending;
