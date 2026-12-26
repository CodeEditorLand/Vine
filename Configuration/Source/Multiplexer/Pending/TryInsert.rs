//! # Vine::Multiplexer::Pending::TryInsert: reserve a slot and insert
//!
//! ## Contract
//!
//! - `Fn(self, <Identifier>, <Sender>) -> Option<Lease::Struct>`: reserves a
//!   slot and inserts the sender; `None` when the budget is exhausted or the
//!   identifier is already present.
//!
//! ## Limits
//!
//! - The caller refuses the request before anything is sent on `None`.

impl Struct {

	/// Reserve a slot and insert the sender.
	///
	/// Returns `None` when the budget is exhausted; the caller refuses the
	/// request before anything is sent.
	pub fn TryInsert(
		self: &Arc<Self>,

		Identifier:u64,

		Sender:oneshot::Sender<GenericResponse>,
	) -> Option<Lease::Struct> {
		self.Used
			.try_update(Ordering::AcqRel, Ordering::Acquire, |Used| {
				if Used < self.Limit { Some(Used + 1) } else { None }
			})
			.ok()?;

		if self.Map.insert(Identifier, Sender).is_err() {
			self.Used.fetch_sub(1, Ordering::AcqRel);

			return None;
		}

		Some(Lease::Struct { Identifier, Pending:self.clone() })
	}
}

use std::sync::{Arc, atomic::Ordering};

use tokio::sync::oneshot;

use crate::Generated::GenericResponse;

use super::{Lease, Struct};
