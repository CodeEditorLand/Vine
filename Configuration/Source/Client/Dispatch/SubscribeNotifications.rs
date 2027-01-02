//! # Client::Dispatch::SubscribeNotifications: subscribe to the notification fan-out
//!
//! ## Contract
//!
//! - `Fn() -> tokio::sync::broadcast::Receiver<Client::Contract::NotificationFrame::ContractNotificationFrame>`:
//!   returns a fresh receiver on
//!   `Client::State::Shared::Registry::NotificationBroadcast::Const`.
//! - `MUST` deliver only frames published after the call: broadcast semantics,
//!   no historical replay.
//!
//! ## Limits
//!
//! - Does not replay notifications emitted before subscribing; dropping the
//!   receiver unsubscribes.

/// Subscribe to the global notification fan-out. Each call returns a fresh
/// receiver that observes every notification fanned out after the call;
/// dropping the receiver unsubscribes.
pub fn Fn() -> tokio::sync::broadcast::Receiver<
	NotificationFrame::ContractNotificationFrame,
> {
	Shared::Registry::NotificationBroadcast::Const.subscribe()
}

use crate::Client::{Contract::NotificationFrame, State::Shared};
