//! # Client::State::Shared::Limits::Broadcast: the notification fan-out capacity
//!
//! ## Contract
//!
//! - `Const: usize = 4096`: frames the `NOTIFICATION_BROADCAST` channel holds
//!   before it drops the oldest for a lagging subscriber.
//! - `MUST NOT` block the producer when a subscriber falls behind: the channel
//!   drops the oldest frames and `ReportNotificationLag` reports the loss.
//!
//! ## Limits
//!
//! - Does not guarantee delivery of every frame to a slow subscriber.

/// Notification frames buffered in the broadcast channel.
pub const Const: usize = 4096;
