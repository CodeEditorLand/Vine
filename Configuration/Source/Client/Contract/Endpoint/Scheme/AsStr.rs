//! # Client::Contract::Endpoint::Scheme::AsStr: the scheme spelling
//!
//! ## Contract
//!
//! - `Fn(self) -> &'static str`: `"http"` for `HTTP`, `"https"` for `HTTPS`.
//!
//! ## Limits
//!
//! - Lowercase only; no other spellings are produced.

impl EndpointSchemeEnum {

	/// The scheme as it appears in a URL.
	pub fn AsStr(self) -> &'static str {
		match self {
			EndpointSchemeEnum::HTTP => "http",

			EndpointSchemeEnum::HTTPS => "https",
		}
	}
}

use super::EndpointSchemeEnum;
