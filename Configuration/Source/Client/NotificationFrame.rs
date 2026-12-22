//! # Client::NotificationFrame: one observed notification frame
//!
//! ## Contract
//!
//! - `NextSequence() -> u64`: returns the next process-wide sequence number
//!   from an `AtomicU64` starting at 1.
//! - `Struct` carries `Direction`, `Sequence`, `SideCarIdentifier`, `Method`,
//!   `Parameters` and `TimestampNanos`; subscribers read it from
//!   `Shared::NOTIFICATION_BROADCAST`.
//! - `MUST` assign each frame a unique sequence number within the process.
//!
//! ## Limits
//!
//! - Does not guarantee frames arrive in sequence order across threads, and
//!   sequence numbers reset on restart.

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

	static Next:AtomicU64 = AtomicU64::new(1);

	Next.fetch_add(1, Ordering::Relaxed)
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
