//! # Client::PublishNotification: fan out one notification
//!
//! ## What this is
//!
//! Internal publisher called from `SendNotification::Fn` after a wire send
//! succeeds (and from the streaming multiplexer once it lands): builds a
//! sequenced `NotificationFrame` with timestamp and sends it on
//! `NOTIFICATION_BROADCAST`.
//!
//! ## What it refuses
//!
//! - Nothing surfaced: `try_send` semantics mean a slow subscriber or full
//!   broadcast does not stall the producer and no failure is returned.

use serde_json::Value;

use crate::{
	Client::{NotificationFrame, Shared},
	DevLog,
};

/// Internal: publish a notification to the broadcast. Called from
/// `SendNotification::Fn` after the wire send succeeds, and
pub fn Fn(
	SideCarIdentifier:&str,

	Method:&str,

	Parameters:&Value,

	Direction:NotificationFrame::Direction,
) {

	let Frame = NotificationFrame::Struct {
		Direction,

		Sequence:NotificationFrame::NextSequence(),

		SideCarIdentifier:SideCarIdentifier.to_string(),

		Method:Method.to_string(),

		Parameters:Parameters.clone(),

		TimestampNanos:DevLog::Now::Fn(),
	};

	let _ = Shared::NOTIFICATION_BROADCAST.send(Frame);
}
