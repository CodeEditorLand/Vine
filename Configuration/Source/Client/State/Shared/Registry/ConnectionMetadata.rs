//! # Client::State::Shared::Registry::ConnectionMetadata: per-sidecar metadata
//!
//! ## Contract
//!
//! - `RegistryConnectionMetadata`: tracks health and last activity for one
//!   sidecar connection.
//! - Classification: operational connection metadata (holds
//!   `Instant`/generation runtime state), not a Container row.
//!
//! ## Limits
//!
//! - A row shape only; the operations live in `Shared::Operations`.

/// Per-sidecar connection metadata tracking health and last activity.
pub struct RegistryConnectionMetadata {
	/// The connection generation that owns this entry. A completion from an
	/// older generation must not update it.
	pub Generation: u64,

	/// Instant of the most recent successful RPC activity.
	pub LastActivity: Instant,

	/// Consecutive failure count since last success.
	pub FailureCount: usize,

	/// Whether the connection is currently considered healthy.
	pub IsHealthy: bool,
}

use std::time::Instant;
