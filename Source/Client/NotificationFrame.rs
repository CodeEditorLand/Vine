//! One observed notification frame fanned out from `SendNotification`
//! (or, once the streaming-channel multiplexer is live, from
//! `Multiplexer`). Subscribers consume frames from the broadcast channel
//! managed by `Shared::NOTIFICATION_BROADCAST`.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

/// Which direction a frame crossed the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
	/// Received from the peer.
	Inbound,

	/// Sent to the peer.
	Outbound,
}

/// The next observation sequence number.
///
/// Monotonic per process; a subscriber can detect a gap even when the frame
/// itself carries no identifier.
pub fn NextSequence() -> u64 {
	static NEXT:AtomicU64 = AtomicU64::new(1);

	NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A single notification frame observed by a broadcast subscriber.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Which direction the frame crossed the boundary.
	pub Direction:Direction,

	/// The process-wide observation sequence.
	pub Sequence:u64,

	/// Identifies the originating sidecar (e.g. `"cocoon-main"`).
	pub SideCarIdentifier:String,

	/// gRPC method name for this notification (e.g.
	/// `"$onDidChangeTextDocument"`).
	pub Method:String,

	/// JSON payload deserialised from the wire.
	pub Parameters:Value,

	/// Monotonic process-relative nanosecond timestamp at fan-out time.
	///
	/// Useful for OTel span correlation without burning a
	/// `SystemTime::now()` per frame.
	pub TimestampNanos:u64,
}
