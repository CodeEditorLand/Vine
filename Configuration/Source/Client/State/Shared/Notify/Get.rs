//! # Client::State::Shared::Notify::Get: fetch or create a notifier
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>) -> Arc<Notify>`: initialises `Const` on first use
//!   and returns the existing notifier or inserts a new one.
//! - `MUST` return one shared notifier per identifier on the normal path.
//!
//! ## Limits
//!
//! - On a map error returns a fresh unshared `Notify`, so two callers can hold
//!   different notifiers for one identifier in that branch.

/// Return the notifier for `SideCarIdentifier`, creating it on first use.
pub fn Fn(SideCarIdentifier:&str) -> Arc<Notify> {

	let Map = Const.get_or_init(BBTreeMap::new);

	match Map.get_or_insert(
		SideCarIdentifier.to_string(),

		Arc::new(Notify::new()),

		|_, Notifier| Notifier.clone(),
	) {
		Ok(Notifier) => Notifier,

		Err(_) => Arc::new(Notify::new()),
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio::sync::Notify;

use super::Const;
