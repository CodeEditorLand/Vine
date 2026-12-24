//! # Client::Contract::Endpoint::Endpoint::SchemeAccess: the scheme accessor
//!
//! ## Contract
//!
//! - `Fn(&self) -> Scheme::Enum`: the transport scheme.
//!
//! ## Limits
//!
//! - Borrows the stored scheme.

impl Struct {
	/// The scheme.
	pub fn Scheme(&self) -> Scheme::Enum { self.Scheme }
}

use super::Struct;

use super::super::Scheme;
