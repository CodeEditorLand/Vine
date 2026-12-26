//! # Client::Contract::Endpoint::Endpoint::Authority: the authority accessor
//!
//! ## Contract
//!
//! - `Fn(&self) -> &str`: the authority (`host:port`).
//!
//! ## Limits
//!
//! - Borrows the stored authority; no validation is repeated.

impl Struct {

	/// The authority (`host:port`).
	pub fn Authority(&self) -> &str { &self.Authority }
}

use super::Struct;
