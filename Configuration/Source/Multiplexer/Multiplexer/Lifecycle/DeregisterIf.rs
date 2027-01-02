//! # Vine::Multiplexer::Core::Multiplexer::Lifecycle::DeregisterIf: drop one instance
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Instance>)`: drops the registry entry only if it
//!   is still `Instance` (`Arc::ptr_eq`).
//!
//! ## Limits
//!
//! - A stale instance cannot remove a newer generation.

impl MultiplexerMultiplexer {
	/// Drop the registry entry only if it is still `Instance`.
	pub fn DeregisterIf(SideCarIdentifier: &str, Instance: &Arc<Self>) {
		let IsSameInstance = Registry::Multiplexers::Const
			.read(SideCarIdentifier, |_, Existing| {
				Arc::ptr_eq(Existing, Instance)
			})
			.unwrap_or(false);

		if IsSameInstance {
			Registry::Multiplexers::Const.remove(SideCarIdentifier);
		}
	}
}

use std::sync::Arc;

use super::super::MultiplexerMultiplexer;
use crate::Multiplexer::Core::Registry;
