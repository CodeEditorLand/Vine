//! # Client::State::Shared::Notify::Fire: wake every waiter
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>)`: calls `notify_waiters` on the notifier for the
//!   identifier when the map and entry exist.
//! - `MUST NOT` create a notifier: a missing map or identifier is a no-op
//!   (`match`).
//!
//! ## Limits
//!
//! - Does not wake a waiter that registers after the call, and does not report
//!   whether any waiter was present.

/// Wake every waiter currently registered for `SideCarIdentifier`.
pub fn Fn(SideCarIdentifier:&str) {

	match Const.get() {
		Some(Map) => {
			let _ = Map.read(SideCarIdentifier, |_, Notifier| {
				Notifier.notify_waiters()
			});
		},

		None => {},
	}
}

use super::Const;
