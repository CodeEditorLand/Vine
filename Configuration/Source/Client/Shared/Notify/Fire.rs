//! # Shared::Notify::Fire: wake every waiter
//!
//! ## What this is
//!
//! Fires the notifier for a sidecar after a successful handshake, unblocking
//! every `WaitForClientConnection` caller.
//!
//! ## What it refuses
//!
//! - A creation: firing an absent notifier is a no-op, because nobody can be
//!   waiting on one that was never handed out.

use super::Const;

pub fn Fn(SideCarIdentifier:&str) {
	match Const.get() {
		Some(Map) => {
			match Map.read().get(SideCarIdentifier) {
				Some(Notifier) => Notifier.notify_waiters(),

				None => {},
			}
		},

		None => {},
	}
}
