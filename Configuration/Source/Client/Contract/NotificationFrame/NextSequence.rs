//! # Client::Contract::NotificationFrame::NextSequence: next observation sequence
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the next process-wide sequence number from an
//!   `AtomicU64` starting at 1.
//!
//! ## Limits
//!
//! - Monotonic per process; sequence numbers reset on restart.

/// The next observation sequence number.
///
/// Monotonic per process; a subscriber can detect a gap even when the frame
/// itself carries no identifier.
pub fn Fn() -> u64 {

	static Next:AtomicU64 = AtomicU64::new(1);

	Next.fetch_add(1, Ordering::Relaxed)
}

use std::sync::atomic::{AtomicU64, Ordering};
