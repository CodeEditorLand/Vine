//! # Client::Contract::NotificationFrame: one observed notification frame
//!
//! ## Contract
//!
//! - `NextSequence::Fn() -> u64`: returns the next process-wide sequence number
//!   from an `AtomicU64` starting at 1.
//! - `ContractNotificationFrame` carries
//!   `Direction::NotificationFrameDirectionEnum`, `Sequence`,
//!   `SideCarIdentifier`, `Method`, `Parameters` and `TimestampNanos`;
//!   subscribers read it from
//!   `Client::State::Shared::Registry::NotificationBroadcast::ref::Const`.
//! - `MUST` assign each frame a unique sequence number within the process.
//!
//! ## Limits
//!
//! - Does not guarantee frames arrive in sequence order across threads, and
//!   sequence numbers reset on restart.

/// A single notification frame observed by a broadcast subscriber.
#[derive(Debug, Clone)]
pub struct ContractNotificationFrame {
	/// Which direction the frame crossed the boundary.
	pub Direction: Direction::NotificationFrameDirectionEnum,

	/// The process-wide observation sequence.
	pub Sequence: u64,

	/// Identifies the originating sidecar (e.g. `"cocoon-main"`).
	pub SideCarIdentifier: String,

	/// gRPC method name for this notification (e.g.
	/// `"$onDidChangeTextDocument"`).
	pub Method: String,

	/// JSON payload deserialised from the wire.
	pub Parameters: Value,

	/// Monotonic process-relative nanosecond timestamp at fan-out time.
	///
	/// Useful for OTel span correlation without burning a
	/// `SystemTime::now()` per frame.
	pub TimestampNanos: u64,
}

pub mod Direction;

pub mod NextSequence;

use serde_json::Value;
