//! # Client::Contract::Endpoint::Scheme: the transport scheme
//!
//! ## Contract
//!
//! - `EndpointSchemeEnum`: `HTTP` (plaintext) or `HTTPS` (TLS).
//! - `AsStr::Fn(self) -> &'static str`: the scheme as it appears in a URL.
//!
//! ## Limits
//!
//! - A classification only.

/// The transport scheme of an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointSchemeEnum {

	/// Plaintext HTTP.
	HTTP,

	/// TLS HTTPS.
	HTTPS,
}

pub mod AsStr;
