//! # Client::Contract::NotificationFrame::Direction: which way a frame crossed
//!
//! ## Contract
//!
//! - `NotificationFrameDirectionEnum`: `Inbound` (received from the peer) or `Outbound` (sent to the
//!   peer).
//!
//! ## Limits
//!
//! - A classification only.

/// Which direction a frame crossed the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationFrameDirectionEnum {

	/// Received from the peer.
	Inbound,

	/// Sent to the peer.
	Outbound,
}
