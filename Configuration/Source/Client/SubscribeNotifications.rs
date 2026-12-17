//! # Client::SubscribeNotifications: subscribe to the notification fan-out
//!
//! ## What this is
//!
//! Returns a fresh broadcast receiver that observes every notification fanned
//! out after subscribe time (broadcast semantics, no historical replay);
//! dropping the receiver unsubscribes.
//!
//! ## What it refuses
//!
//! - No replay: notifications emitted before subscribing are not delivered.

use crate::Client::{NotificationFrame, Shared};

/// Subscribe to the global notification fan-out. Each call returns a fresh
/// receiver that observes every notification fanned
pub fn Fn() -> tokio::sync::broadcast::Receiver<NotificationFrame::Struct> {

	Shared::NOTIFICATION_BROADCAST.subscribe()
}
