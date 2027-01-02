//! # Vine::Multiplexer::Core::Registry::Multiplexers: the sidecar registry
//!
//! ## Contract
//!
//! - `Const`: process-wide registry, one entry per sidecar identifier; lookup
//!   site for `SendNotification` / `SendRequest` when `LAND_VINE_STREAMING=1`.
//!
//! ## Limits
//!
//! - Entries are removed by `DeregisterIf` and `Close`.

lazy_static! {

	/// Process-wide registry, one entry per sidecar identifier.
	/// Lookup site for `SendNotification` / `SendRequest` to consult
	/// when `LAND_VINE_STREAMING=1`.
	pub(in crate::Multiplexer) static ref Const:BBTreeMap<String, Arc<Multiplexer>> =
		BBTreeMap::new();
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use lazy_static::lazy_static;

use super::super::Multiplexer::MultiplexerMultiplexer as Multiplexer;
