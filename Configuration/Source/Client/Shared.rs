//! # Vine::Client::Shared
//!
//! Module-private state for the Vine client: connection pool, per-
//! connection metadata, the broadcast fan-out, the shutdown flag, plus
//! the constants and message-size validator every entry-point shares.
//!
//! ## Why six items share this file
//!
//! They are one mechanism over two private statics - `CONNECTION_METADATA` and
//! `SIDECAR_CLIENTS`. `RecordSideCarFailure`, `UpdateSideCarActivity` and
//! `ReportNotificationLag` all read and write those maps, and `CocoonClient`
//! and `ConnectionMetadata` are the types of their contents. Splitting the
//! public items apart would force both statics to `pub(crate)` so five modules
//! could reach them, which is a worse structure than one file that owns the
//! state and the operations on it.
//!
//! This is the documented exception to one-definition-per-file for a mechanism.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicBool, Ordering},
	},
	time::Instant,
};

use dashmap::DashMap;
use lazy_static::lazy_static;
use parking_lot::Mutex;

pub mod Attempts;

pub mod Broadcast;

pub mod Default;

pub mod Interval;

pub mod Message;

pub mod Notify;

pub mod Shutdown;

pub mod Legacy;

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

	static NEXT:AtomicU64 = AtomicU64::new(1);

	NEXT.fetch_add(1, Ordering::AcqRel)
}

/// The generation currently owning `SideCarIdentifier`, if any.
pub fn ConnectionGeneration(SideCarIdentifier:&str) -> Option<u64> {
	CONNECTION_METADATA
		.lock()
		.get(SideCarIdentifier)
		.map(|Metadata| Metadata.Generation)
}

lazy_static! {

	/// Connection pool mapping sidecar identifiers to their gRPC clients.
	///
	/// Populated by `ConnectToSideCar` on success; consumed by
	/// `SendRequest`, `SendNotification`, and `DisconnectFromSideCar`.
	/// Sharded `DashMap` so concurrent `SendRequest` client lookups
	/// (parallel LSP calls) never serialize on a single global lock.
	pub static ref SIDECAR_CLIENTS: DashMap<String, CocoonClient> = DashMap::new();

	/// Per-connection metadata keyed by sidecar identifier.
	///
	/// Tracks activity timestamps, failure counts, and health flags
	/// used by `CheckSideCarHealth` and the failure-eviction logic in
	/// `RecordSideCarFailure`.
	pub static ref CONNECTION_METADATA: Arc<Mutex<HashMap<String, ConnectionMetadata>>> =
		Arc::new(Mutex::new(HashMap::new()));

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
/// `crate::Client::Shared::Attempts::Const` consecutive failures.
///
/// Increments the failure counter and marks the connection unhealthy.
/// Once the counter passes `crate::Client::Shared::Attempts::Const` the pooled
/// client is evicted from `SIDECAR_CLIENTS` so the next caller gets
/// `ClientNotConnected` and triggers a fresh reconnect instead of
/// hammering a dead channel.
///
/// # Parameters
///
/// * `SideCarIdentifier` - identifies the sidecar that experienced a failure.
pub fn RecordSideCarFailure(SideCarIdentifier:&str, Generation:Option<u64>) {
	let ShouldEvict = {
		let mut Metadata = CONNECTION_METADATA.lock();

		match Metadata.get_mut(SideCarIdentifier) {
			Some(Connection) => {
				// A failure from an older generation is stale evidence.
				if Generation
					.is_some_and(|Expected| Connection.Generation != Expected)
				{
					false
				} else {
					Connection.FailureCount += 1;

					Connection.IsHealthy = false;

					Connection.FailureCount
						>= crate::Client::Shared::Attempts::Const
				}
			},

			None => false,
		}
	};

	if ShouldEvict && SIDECAR_CLIENTS.remove(SideCarIdentifier).is_some() {
		crate::dev_log!(
			"grpc",
			"warn: [VineClient] evicting pooled client for sidecar '{}' after \
			 {} consecutive failures",
			SideCarIdentifier,
			crate::Client::Shared::Attempts::Const,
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
	let mut Metadata = CONNECTION_METADATA.lock();

	match Metadata.get_mut(SideCarIdentifier) {
		Some(Connection) => {
			// A completion from an older generation is not activity of this
			// one.
			if Generation
				.is_some_and(|Expected| Connection.Generation != Expected)
			{
				return;
			}

			Connection.LastActivity = Instant::now();

			Connection.FailureCount = 0;

			Connection.IsHealthy = true;
		},

		None => {},
	}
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
	crate::dev_log!(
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
