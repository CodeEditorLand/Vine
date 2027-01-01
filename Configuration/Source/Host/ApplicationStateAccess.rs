//! # Vine::Host::ApplicationStateAccess: opaque embedder state handle
//!
//! ## Contract
//!
//! - `HostApplicationStateAccess`: the opaque application-state handle exposed
//!   to Vine handlers. Embedders downcast or call sub-trait methods declared in
//!   their own crate.
//!
//! ## Limits
//!
//! - Vine itself never reaches into the state; handlers do.

/// Opaque application-state handle exposed to Vine handlers.
///
/// Embedders downcast or call sub-trait methods declared in their own crate.
/// Vine itself never reaches into the state; handlers do.
pub trait HostApplicationStateAccess: Send + Sync {
	/// Returns the embedder name (e.g. "Mountain", "Air"). Useful for
	/// diagnostic logs that fan in from multiple hosts.
	fn EmbedderName(&self) -> &'static str;
}
