//! # Vine::Multiplexer::Core::Multiplexer::Access::SideCarIdentifierBorrow: sidecar label
//!
//! ## Contract
//!
//! - `Fn(&self) -> &str`: borrows the side-car identifier this multiplexer is
//!   paired with.
//!
//! ## Limits
//!
//! - Borrows the stored identifier; no allocation.

impl MultiplexerMultiplexer {
	/// Borrow the side-car identifier that identifies which remote endpoint
	/// this multiplexer is paired with.
	pub fn SideCarIdentifierBorrow(&self) -> &str { &self.SideCarIdentifier }
}

use super::super::MultiplexerMultiplexer;
