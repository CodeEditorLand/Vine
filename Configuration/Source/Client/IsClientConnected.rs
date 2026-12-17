//! # Client::IsClientConnected: is a sidecar in the connection pool
//!
//! ## What this is
//!
//! Cheap read of the shared connection-pool map: true when the named sidecar
//! has a live entry and the client is not shutting down; no RPC is issued.
//!
//! ## What it refuses
//!
//! - A shutting-down client: returns `false` even if a pool entry exists.

use crate::Client::{IsShuttingDown, Shared::SIDECAR_CLIENTS};

/// Whether the named sidecar currently has a live entry in the connection pool.
/// Cheap read of the shared map; no RPC issued
pub fn Fn(SideCarIdentifier:&str) -> bool {

	if IsShuttingDown::Fn() {
		return false;
	}

	SIDECAR_CLIENTS.contains_key(SideCarIdentifier)
}
