//! # Vine::Multiplexer::Core::Multiplexer::Registry::Lookup: find a sidecar's mux
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>) -> Option<Arc<Struct>>`: looks up the multiplexer
//!   for a sidecar; `None` when no streaming connection is open.
//!
//! ## Limits
//!
//! - The caller falls back to the unary path on `None`.

impl MultiplexerMultiplexer {
	/// Look up the multiplexer for a sidecar. Returns `None` if no
	/// streaming connection has been opened for that sidecar (the
	/// caller should fall back to the unary path).
	pub fn Lookup(SideCarIdentifier: &str) -> Option<Arc<Self>> {
		Registry::Multiplexers::Const.get_cloned(SideCarIdentifier)
	}
}

use std::sync::Arc;

use super::super::MultiplexerMultiplexer;
use crate::Multiplexer::Core::Registry;
