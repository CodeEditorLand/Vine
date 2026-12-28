//! # Client::Lifecycle::SubscriberCount: active broadcast subscribers
//!
//! ## Contract
//!
//! - `Fn() -> usize`: returns
//!   `Shared::NOTIFICATION_BROADCAST.receiver_count()`.
//!
//! ## Limits
//!
//! - Diagnostic only: the count names no subscriber and proves nothing about
//!   which component holds a receiver; a dropped receiver stops being counted.

/// Number of currently-active broadcast subscribers. Diagnostic; useful for
/// validating that subscribers haven't leaked.
pub fn Fn() -> usize {

	Shared::Registry::NotificationBroadcast::Const.receiver_count()
}

use crate::Client::State::Shared;
