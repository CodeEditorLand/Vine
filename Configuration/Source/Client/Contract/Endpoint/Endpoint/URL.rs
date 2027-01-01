//! # Client::Contract::Endpoint::Endpoint::URL: render the endpoint URL
//!
//! ## Contract
//!
//! - `Fn(&self) -> String`: renders `scheme://authority`.
//!
//! ## Limits
//!
//! - Does not percent-encode or normalise the authority.

impl EndpointEndpoint {

	/// The URL handed to the tonic channel builder.
	pub fn URL(&self) -> String {
		format!("{}://{}", self.Scheme.AsStr(), self.Authority)
	}
}

use super::EndpointEndpoint;
