//! # Client::SubscriberCount: active broadcast subscribers
//!
//! ## What this is
//!
//! Diagnostic count of currently active notification broadcast subscribers,
//! useful for validating that subscribers have not leaked.
//!
//! ## What it refuses
//!
//! - Nothing: it is a read of `receiver_count()`; dropping a receiver
//!   unsubscribes.

use crate::Client::Shared;

/// Number of currently-active broadcast subscribers. Diagnostic; useful for
/// validating that subscribers haven't leaked.
pub fn Fn() -> usize { Shared::NOTIFICATION_BROADCAST.receiver_count() }
