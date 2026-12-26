//! # Client::State::Shared::Operations::RecordSideCarFailure: record a failure
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Generation>)`: increments the failure counter
//!   and marks the connection unhealthy; once the counter reaches
//!   `Limits::Attempt::Const` the pooled client is evicted.
//! - `MUST` ignore a stale generation.
//!
//! ## Limits
//!
//! - Does not schedule a reconnect; the next caller triggers it.

/// Records a sidecar failure and evicts the pooled client after
/// `crate::Client::State::Shared::Limits::Attempt::Const` consecutive failures.
///
/// Increments the failure counter and marks the connection unhealthy.
/// Once the counter reaches
/// `crate::Client::State::Shared::Limits::Attempt::Const` the pooled client is
/// evicted from `SideCarClients::Const` so the next caller
/// gets `ClientNotConnected` and triggers a fresh reconnect instead of
/// hammering a dead channel.
///
/// # Parameters
///
/// * `SideCarIdentifier` - identifies the sidecar that experienced a failure.
pub fn Fn(SideCarIdentifier:&str, Generation:Option<u64>) {

	if CONNECTION_METADATA
		.update(SideCarIdentifier, |_, Connection| {
			// A failure from an older generation is stale evidence.
			if Generation
				.is_some_and(|Expected| Connection.Generation != Expected)

			{
				false
			} else {
				Connection.FailureCount += 1;

				Connection.IsHealthy = false;

				Connection.FailureCount >= Attempt::Const
			}
		})
		.unwrap_or(false)

		&& SIDECAR_CLIENTS.remove(SideCarIdentifier).is_some()

	{
		dev_log!(
			"grpc",

			"warn: [VineClient] evicting pooled client for sidecar '{}' after \
			 {} consecutive failures",
			SideCarIdentifier,

			Attempt::Const,
		);
	}
}

use crate::{
	Client::State::Shared::{
		Limits::Attempt,
		Registry::{
			ConnectionMetadataMap::Const as CONNECTION_METADATA,
			SideCarClients::Const as SIDECAR_CLIENTS,
		},
	},
	dev_log,
};
