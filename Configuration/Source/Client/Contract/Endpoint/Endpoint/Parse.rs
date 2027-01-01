//! # Client::Contract::Endpoint::Endpoint::Parse: parse one endpoint
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Struct, VineError>`: accepts `host:port`, `http://host:port`
//!   and `https://host:port`; a bare authority defaults to
//!   `Scheme::EndpointSchemeEnum::HTTP`.
//! - Refuses an empty string, a string longer than 256 bytes, whitespace, a
//!   scheme other than `http`/`https`, an empty authority, and an authority
//!   carrying a path.
//!
//! ## Limits
//!
//! - Does not resolve or validate the host or port.

impl EndpointEndpoint {

	/// Parse `Text` as an endpoint, accepting `host:port`, `http://host:port`
	/// and `https://host:port`.
	pub fn Parse(Text:&str) -> Result<Self, VineError> {
		if Text.is_empty() {
			return Err(VineError::InvalidMessageFormat(
				"endpoint cannot be empty".to_string(),
			));
		}

		if Text.len() > 256 {
			return Err(VineError::InvalidMessageFormat(
				"endpoint exceeds the 256 byte limit".to_string(),
			));
		}

		if Text.chars().any(char::is_whitespace) {
			return Err(VineError::InvalidMessageFormat(
				"endpoint contains whitespace".to_string(),
			));
		}

		let (Scheme, Authority) = match Text.split_once("://") {
			Some((Prefix, Rest)) => {
				(
					match Prefix {
						"http" => Scheme::EndpointSchemeEnum::HTTP,

						"https" => Scheme::EndpointSchemeEnum::HTTPS,

						Other => {
							return Err(VineError::InvalidMessageFormat(
								format!(
									"unsupported endpoint scheme '{}'",

									Other
								),
							));
						},
					},

					Rest,
				)
			},

			None => (Scheme::EndpointSchemeEnum::HTTP, Text),
		};

		if Authority.is_empty() || Authority.starts_with('/') {
			return Err(VineError::InvalidMessageFormat(
				"endpoint authority cannot be empty".to_string(),
			));
		}

		if Authority.contains('/') {
			return Err(VineError::InvalidMessageFormat(
				"endpoint authority must not carry a path".to_string(),
			));
		}

		Ok(Self { Authority:Authority.to_string(), Scheme })
	}
}

use super::{super::Scheme, EndpointEndpoint};

use crate::Error::VineError::ErrorVineError as VineError;
