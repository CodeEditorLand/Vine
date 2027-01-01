//! # Client::Contract::Endpoint::Endpoint::SchemeAccess: the scheme accessor
//!
//! ## Contract
//!
//! - `Fn(&self) -> Scheme::EndpointSchemeEnum`: the transport scheme.
//!
//! ## Limits
//!
//! - Borrows the stored scheme.

impl EndpointEndpoint {

	/// The scheme.
	pub fn Scheme(&self) -> Scheme::EndpointSchemeEnum { self.Scheme }
}

use super::{super::Scheme, EndpointEndpoint};
