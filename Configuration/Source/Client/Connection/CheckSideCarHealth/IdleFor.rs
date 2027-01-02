//! # Client::Connection::CheckSideCarHealth::IdleFor: time since last activity
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier) -> Option<Duration>`: time since `LastActivity`, or
//!   `None` when absent.
//!
//! ## Limits
//!
//! - Idleness is reported separately from health; a quiet sidecar is still
//!   ready.

/// How long ago the connection last carried a successful call.
///
/// Idleness is reported separately from health: a quiet sidecar is still ready.
pub fn Fn(SideCarIdentifier: &str) -> Option<Duration> {
	CONNECTION_METADATA.read(SideCarIdentifier, |_, Connection| {
		Hosted::Time::System_Clock::System_Clock::Instant_Now()
			.saturating_duration_since(Connection.LastActivity)
	})
}

use std::time::Duration;

use crate::Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA;
