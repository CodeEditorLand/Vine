//! # Client::SubscribeNotifications: subscribe to the notification fan-out
//!
//! ## Contract
//!
//! - `Fn() -> tokio::sync::broadcast::Receiver<NotificationFrame::Struct>`:
//!   returns a fresh receiver on `Shared::NOTIFICATION_BROADCAST`.
//! - `MUST` deliver only frames published after the call: broadcast semantics,
//!   no historical replay.
//!
//! ## Limits
//!
//! - Does not replay notifications emitted before subscribing; dropping the
//!   receiver unsubscribes.

use crate::Client::{NotificationFrame, Shared};

/// Subscribe to the global notification fan-out. Each call returns a fresh
/// receiver that observes every notification fanned out after the call;
/// dropping the receiver unsubscribes.
pub fn Fn() -> tokio::sync::broadcast::Receiver<NotificationFrame::Struct> {

	Shared::NOTIFICATION_BROADCAST.subscribe()
}
