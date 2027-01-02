//! # Vine::Multiplexer::State::Pending::TryInsert: reserve a slot and insert
//!
//! ## Contract
//!
//! - `Fn(self, <Identifier>, <Sender>) -> Option<Lease::PendingLease>`:
//!   reserves a slot and inserts the sender; `None` when the budget is
//!   exhausted or the identifier is already present.
//!
//! ## Limits
//!
//! - The caller refuses the request before anything is sent on `None`.
//! - An existing live sender for the same identifier is left untouched.

impl MultiplexerPending {
	/// Reserve a slot and insert the sender.
	///
	/// Returns `None` when the budget is exhausted or `Identifier` is already
	/// live; a live sender under that identifier is left untouched. The caller
	/// refuses the request before anything is sent.
	pub fn TryInsert(
		self: &Arc<Self>,

		Identifier: u64,

		Sender: oneshot::Sender<GenericResponse>,
	) -> Option<Lease::PendingLease> {
		self.Used
			.try_update(Ordering::AcqRel, Ordering::Acquire, |Used| {
				if Used < self.Limit { Some(Used + 1) } else { None }
			})
			.ok()?;

		// `update_or_insert` replaces nothing: when the identifier is already
		// present the closure runs with the live sender kept in the map and the
		// new sender is dropped, so the original waiter is never orphaned.
		let Inserted = self
			.Map
			.update_or_insert(Identifier, Sender, |_, _, _Rejected| {})
			.map(|Existing| Existing.is_none())
			.unwrap_or(false);

		if !Inserted {
			self.Used.fetch_sub(1, Ordering::AcqRel);

			return None;
		}

		Some(Lease::PendingLease { Identifier, Pending: self.clone() })
	}
}

use std::sync::{Arc, atomic::Ordering};

use tokio::sync::oneshot;

use crate::Generated::GenericResponse;
use super::{Lease, MultiplexerPending};
