//! # Client::PublishNotification: fan out one notification
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <Direction>)`: builds a
//!   `NotificationFrame::Struct` with a fresh sequence and `DevLog::Now::Fn()`
//!   timestamp and sends it on `Shared::NOTIFICATION_BROADCAST`.
//! - `MUST NOT` stall the producer: the broadcast `send` result is discarded.
//!
//! ## Limits
//!
//! - Does not report a dropped frame or a lagging subscriber; recv loops call
//!   `ReportNotificationLag` for that. With no receivers the frame is simply
//!   discarded.

use serde_json::Value;

use crate::{
	Client::{NotificationFrame, Shared},
	DevLog,
};

/// Publish one notification frame to the broadcast channel. Called from
/// `SendNotification::Fn` after the wire send succeeds and from the streaming
/// multiplexer; the send result is discarded.
pub fn Fn(
	SideCarIdentifier:&str,

	Method:&str,

	Parameters:&Value,

	Direction:NotificationFrame::Direction,
) {

	let Frame = NotificationFrame::Struct {
		Direction,

		Method:Method.to_string(),

		Parameters:Parameters.clone(),

		Sequence:NotificationFrame::NextSequence(),

		SideCarIdentifier:SideCarIdentifier.to_string(),

		TimestampNanos:DevLog::Now::Fn(),
	};

	let _ = Shared::NOTIFICATION_BROADCAST.send(Frame);
}
