//! # Vine::Multiplexer::State::Pending::Lease::ImplDrop: release on drop
//!
//! ## Contract
//!
//! - Implements `Drop` by calling `Multiplexer::State::Pending::Remove::Fn(self.Identifier)`.
//!
//! ## Limits
//!
//! - A dropped lease removes its entry exactly once.

impl Drop for PendingLease {
	fn drop(&mut self) { self.Pending.Remove(self.Identifier); }
}

use super::PendingLease;
