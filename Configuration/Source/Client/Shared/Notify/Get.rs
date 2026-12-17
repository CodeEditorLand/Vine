//! # Shared::Notify::Get: fetch or create a notifier
//!
//! ## What this is
//!
//! Returns the notifier for a sidecar, creating it on first use.
//!
//! ## What it refuses
//!
//! - A second notifier for one sidecar: the read path returns the existing one
//!   and the write path inserts only when absent.

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio::sync::Notify;

use super::Const;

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
