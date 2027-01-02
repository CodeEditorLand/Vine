//! # Client::State::Shared::Operations::UpdateSideCarActivity: refresh activity
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Generation>)`: refreshes `LastActivity`, resets
//!   `FailureCount` and marks the connection healthy for the matching
//!   generation.
//! - `MUST` ignore a completion from an older generation.
//!
//! ## Limits
//!
//! - A no-op when no metadata entry exists.

/// Refreshes the last-activity timestamp and resets the failure counter
/// for a sidecar.
///
/// # Parameters
///
/// * `SideCarIdentifier` - identifies the sidecar whose metadata to update.
pub fn Fn(SideCarIdentifier: &str, Generation: Option<u64>) {
	CONNECTION_METADATA.update(SideCarIdentifier, |_, Connection| {
		// A completion from an older generation is not activity of this
		// one.
		if Generation.is_some_and(|Expected| Connection.Generation != Expected)
		{
			return;
		}

		Connection.LastActivity = Hosted::Time::System_Clock::System_Clock::Instant_Now();

		Connection.FailureCount = 0;

		Connection.IsHealthy = true;
	});
}

use crate::Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA;
