//! # Vine::Error::Delivery::IsSafeToFallback: replay safety predicate
//!
//! ## Contract
//!
//! - `Fn(&self) -> bool`: `true` only for `NotAdmitted` and `NotSent`.
//!
//! ## Limits
//!
//! - A caller may retry on another transport in exactly this case; every other
//!   outcome is terminal or ambiguous.

impl ErrorDelivery {
	/// True only when no frame could have reached the peer.
	///
	/// A caller may retry on another transport in exactly this case. Every
	/// other outcome is either a terminal application result or ambiguous, and
	/// replaying an ambiguous mutation is never safe.
	pub fn IsSafeToFallback(&self) -> bool {
		matches!(
			self,
			ErrorDelivery::NotAdmitted(_) | ErrorDelivery::NotSent(_)
		)
	}
}

use super::ErrorDelivery;
