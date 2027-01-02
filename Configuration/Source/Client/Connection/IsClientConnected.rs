//! # Client::Connection::IsClientConnected: is a sidecar in the connection pool
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>) -> bool`: `false` while `Client::Lifecycle::IsShuttingDown::Fn()` is
//!   true, otherwise `SIDECAR_CLIENTS.contains_key`; no RPC is issued.
//! - `MUST NOT` treat a pooled entry as reachable; this only reports the map.
//!
//! ## Limits
//!
//! - Does not check health, generation or a live channel, and can be stale
//!   immediately after it returns.

/// Whether the named sidecar currently has a live entry in the connection pool.
/// Cheap read of the shared map; no RPC issued.
pub fn Fn(SideCarIdentifier: &str) -> bool {
	if IsShuttingDown::Fn() {
		return false;
	}

	SIDECAR_CLIENTS.contains_key(SideCarIdentifier)
}

use crate::Client::{
	Lifecycle::IsShuttingDown,
	State::Shared::Registry::SideCarClients::Const as SIDECAR_CLIENTS,
};
