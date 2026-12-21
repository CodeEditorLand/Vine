//! # Vine::Client::Shared: shared client state and operations
//!
//! ## Contract
//!
//! - Holds the connection pool `SIDECAR_CLIENTS`, per-connection metadata
//!   `CONNECTION_METADATA` and the notification broadcast
//!   `NOTIFICATION_BROADCAST`, plus the operations over them: `NextGeneration`,
//!   `ConnectionGeneration`, `RecordSideCarFailure`, `UpdateSideCarActivity`,
//!   `ReportNotificationLag` and `ValidateMessageSize`.
//! - `RecordSideCarFailure` evicts the pooled client when `FailureCount`
//!   reaches `Attempt::Const`, and ignores a stale generation;
//!   `UpdateSideCarActivity` resets the counter and marks the connection
//!   healthy only for the matching generation.
//! - Refuses an oversized payload in `ValidateMessageSize` with
//!   `VineError::MessageTooLarge` (`Result`).
//!
//! ## Limits
//!
//! - Does not bound map growth: entries are removed only by
//!   `DisconnectFromSideCar` and eviction, and `ReportNotificationLag` only
//!   logs.
//! - Holds several public definitions as a documented multi-item exception;
//!   they share the same two statics.

use std::{
	sync::atomic::{AtomicBool, Ordering},
	time::Instant,
};

use bbtree::BBTreeMap;
use lazy_static::lazy_static;

pub mod Attempt;

pub mod Broadcast;

pub mod Default;

pub mod Interval;

pub mod Message;

pub mod Notify;

pub mod Shutdown;

pub mod Retry;

use crate::{
	Client::NotificationFrame,
	Error::VineError,
	Generated::cocoon_service_client::CocoonServiceClient,
};

/// Cocoon gRPC client over a tonic transport channel.
pub type CocoonClient = CocoonServiceClient<tonic::transport::Channel>;

/// Per-sidecar connection metadata tracking health and last activity.
pub struct ConnectionMetadata {
	/// The connection generation that owns this entry. A completion from an
	/// older generation must not update it.
	pub Generation:u64,

	/// Instant of the most recent successful RPC activity.
	pub LastActivity:Instant,

	/// Consecutive failure count since last success.
	pub FailureCount:usize,

	/// Whether the connection is currently considered healthy.
	pub IsHealthy:bool,
}

/// Allocate a new connection generation. Generations are process-local and
/// never reused, so a stale task can be told apart from the live connection.
pub fn NextGeneration() -> u64 {
	use std::sync::atomic::AtomicU64;

	static Next:AtomicU64 = AtomicU64::new(1);

	Next.fetch_add(1, Ordering::AcqRel)
}

/// The generation currently owning `SideCarIdentifier`, if any.
pub fn ConnectionGeneration(SideCarIdentifier:&str) -> Option<u64> {
	CONNECTION_METADATA
		.read(SideCarIdentifier, |_, Metadata| Metadata.Generation)
}

lazy_static! {

	/// Connection pool mapping sidecar identifiers to their gRPC clients.
	///
	/// Populated by `ConnectToSideCar` on success; consumed by
	/// `SendRequest`, `SendNotification`, and `DisconnectFromSideCar`.
	/// Concurrent `BBTreeMap` so parallel LSP `SendRequest` lookups do
	/// not serialize on a single global lock.
	pub static ref SIDECAR_CLIENTS: BBTreeMap<String, CocoonClient> =
		BBTreeMap::new();

	/// Per-connection metadata keyed by sidecar identifier.
	///
	/// Tracks activity timestamps, failure counts, and health flags
	/// used by `CheckSideCarHealth` and the failure-eviction logic in
	/// `RecordSideCarFailure`.
	pub static ref CONNECTION_METADATA: BBTreeMap<String, ConnectionMetadata> =
		BBTreeMap::new();

	/// Global notification broadcast channel.
	///
	/// Every successful wire send publishes a `NotificationFrame` here
	/// so broadcast subscribers (Effect-TS fibers, OTel emitters, future
	/// Mist-WS bridge, dev log) observe the flow concurrently.
	pub static ref NOTIFICATION_BROADCAST: tokio::sync::broadcast::Sender<NotificationFrame::Struct> = {
		let (Sender, _) = tokio::sync::broadcast::channel(Broadcast::Const);

		Sender
	};
}

/// Records a sidecar failure and evicts the pooled client after
/// `crate::Client::Shared::Attempt::Const` consecutive failures.
///
/// Increments the failure counter and marks the connection unhealthy.
/// Once the counter reaches `crate::Client::Shared::Attempt::Const` the pooled
/// client is evicted from `SIDECAR_CLIENTS` so the next caller gets
/// `ClientNotConnected` and triggers a fresh reconnect instead of
/// hammering a dead channel.
///
/// # Parameters
///
/// * `SideCarIdentifier` - identifies the sidecar that experienced a failure.
pub fn RecordSideCarFailure(SideCarIdentifier:&str, Generation:Option<u64>) {
	let ShouldEvict = CONNECTION_METADATA
		.update(SideCarIdentifier, |_, Connection| {
			// A failure from an older generation is stale evidence.
			if Generation
				.is_some_and(|Expected| Connection.Generation != Expected)
			{
				false
			} else {
				Connection.FailureCount += 1;

				Connection.IsHealthy = false;

				Connection.FailureCount >= crate::Client::Shared::Attempt::Const
			}
		})
		.unwrap_or(false);

	if ShouldEvict && SIDECAR_CLIENTS.remove(SideCarIdentifier).is_some() {
		dev_log!(
			"grpc",
			"warn: [VineClient] evicting pooled client for sidecar '{}' after \
			 {} consecutive failures",
			SideCarIdentifier,
			crate::Client::Shared::Attempt::Const,
		);
	}
}

/// Refreshes the last-activity timestamp and resets the failure counter
/// for a sidecar.
///
/// # Parameters
///
/// * `SideCarIdentifier` - identifies the sidecar whose metadata to update.
pub fn UpdateSideCarActivity(SideCarIdentifier:&str, Generation:Option<u64>) {
	CONNECTION_METADATA.update(SideCarIdentifier, |_, Connection| {
		// A completion from an older generation is not activity of this
		// one.
		if Generation.is_some_and(|Expected| Connection.Generation != Expected)
		{
			return;
		}

		Connection.LastActivity = Instant::now();

		Connection.FailureCount = 0;

		Connection.IsHealthy = true;
	});
}

/// Reports a notification subscriber falling behind the broadcast channel.
///
/// `NOTIFICATION_BROADCAST` drops the oldest frames when a subscriber lags
/// (`broadcast::error::RecvError::Lagged`); recv loops call this with the
/// skipped-frame count so the loss is visible instead of silent.
///
/// # Parameters
///
/// * `SubscriberIdentity` - label identifying the lagging subscriber.
/// * `SkippedFrames` - number of frames that were dropped.
pub fn ReportNotificationLag(SubscriberIdentity:&str, SkippedFrames:u64) {
	dev_log!(
		"grpc",
		"warn: [VineClient] notification subscriber '{}' lagged; {} frame(s) \
		 dropped by the broadcast channel",
		SubscriberIdentity,
		SkippedFrames
	);
}

/// Validates that a byte payload does not exceed the maximum message size.
///
/// Rejects messages above `crate::Client::Shared::Message::Const` to bound the
/// worst-case gRPC frame. Mirrors tonic's own check so callers don't pay the
/// codec round-trip for an oversize payload.
///
/// # Parameters
///
/// * `Data` - byte slice to validate.
///
/// # Errors
///
/// Returns `VineError::MessageTooLarge` when the payload exceeds the limit.
pub fn ValidateMessageSize(Data:&[u8]) -> Result<(), VineError> {
	if Data.len() > crate::Client::Shared::Message::Const {
		Err(VineError::MessageTooLarge {
			ActualSize:Data.len(),

			MaxSize:crate::Client::Shared::Message::Const,
		})
	} else {
		Ok(())
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// `ValidateMessageSize` accepts the ceiling and refuses one byte above it.
	#[test]
	fn MessageSizeBoundaryIsExact() {
		let Limit = crate::Client::Shared::Message::Const;

		assert_eq!(Limit, crate::Policy::MaxMessageBytes);

		let AtLimit = vec![0u8; Limit];

		let Above = vec![0u8; Limit + 1];

		assert!(ValidateMessageSize(&AtLimit).is_ok());

		match ValidateMessageSize(&Above) {
			Err(VineError::MessageTooLarge { ActualSize, MaxSize }) => {
				assert_eq!(ActualSize, Limit + 1);

				assert_eq!(MaxSize, Limit);
			},

			Other => panic!("expected MessageTooLarge, got {Other:?}"),
		}
	}
}
