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

use std::{
	collections::HashMap,
	sync::Arc,
};

use parking_lot::RwLock;
use tokio::sync::Notify;

use super::Const;

pub fn Fn(SideCarIdentifier:&str) -> Arc<Notify> {
	let Map = Const
		.get_or_init(|| Arc::new(RwLock::new(HashMap::new())));

	{
		let Read = Map.read();

		match Read.get(SideCarIdentifier) {
			Some(Notify) => return Notify.clone(),

			None => {},
		}
	}

	let mut Write = Map.write();

	Write
		.entry(SideCarIdentifier.to_string())
		.or_insert_with(|| Arc::new(Notify::new()))
		.clone()
}
