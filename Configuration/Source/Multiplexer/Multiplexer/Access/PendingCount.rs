//! # Vine::Multiplexer::Multiplexer::Access::PendingCount: waiting requests
//!
//! ## Contract
//!
//! - `Fn(&self) -> usize`: the number of requests currently waiting for a
//!   response.
//!
//! ## Limits
//!
//! - A diagnostic; counts the pending map by scan.

use super::super::Struct;

impl Struct {
	/// The number of requests currently waiting for a response.
	pub fn PendingCount(&self) -> usize { self.Pending.Len() }
}
