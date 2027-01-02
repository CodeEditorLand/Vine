//! # Client::Dispatch::PublishNotification: fan out one notification
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <Direction>)`: builds a
//!   `Client::Contract::NotificationFrame::ContractNotificationFrame` with a fresh sequence and
//!   `DevLog::Now::Fn()` timestamp and sends it on
//!   `Client::State::Shared::Registry::NotificationBroadcast::Const`.
//! - `MUST NOT` stall the producer: the broadcast `send` result is discarded.
//!
//! ## Limits
//!
//! - Does not report a dropped frame or a lagging subscriber; recv loops call
//!   `ReportNotificationLag` for that. With no receivers the frame is simply
//!   discarded.

/// Publish one notification frame to the broadcast channel. Called from
/// `SendNotification::Fn` after the wire send succeeds and from the streaming
/// multiplexer; the send result is discarded.
pub fn Fn(
	SideCarIdentifier: &str,

	Method: &str,

	Parameters: &Value,

	Direction: NotificationFrame::Direction::NotificationFrameDirectionEnum,
) {
	let _ = Shared::Registry::NotificationBroadcast::Const.send(
		NotificationFrame::ContractNotificationFrame {
			Direction,

			Method: Method.to_string(),

			Parameters: Parameters.clone(),

			Sequence: NotificationFrame::NextSequence::Fn(),

			SideCarIdentifier: SideCarIdentifier.to_string(),

			TimestampNanos: DevLog::Now::Fn(),
		},
	);
}

use serde_json::Value;

use crate::{
	Client::{Contract::NotificationFrame, State::Shared},
	DevLog,
};
