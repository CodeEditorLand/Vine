//! # Client::Endpoint: one typed endpoint, parsed once
//!
//! ## Contract
//!
//! - `Endpoint::Parse(<Text>) -> Result<Endpoint, VineError>`: accepts
//!   `host:port`, `http://host:port` and `https://host:port`; a bare authority
//!   defaults to `Scheme::HTTP`.
//! - `Endpoint::URL() -> String`: renders `scheme://authority`.
//! - Refuses an empty string, a string longer than 256 bytes, whitespace, a
//!   scheme other than `http`/`https`, an empty authority, and an authority
//!   carrying a path (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not resolve or validate the host or port; any non-empty authority
//!   without `/` is accepted.

use crate::Error::VineError;

/// The transport scheme of an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {

	/// Plaintext HTTP.
	HTTP,

	/// TLS HTTPS.
	HTTPS,
}

impl Scheme {

	/// The scheme as it appears in a URL.
	pub fn AsStr(self) -> &'static str {
		match self {
			Scheme::HTTP => "http",

			Scheme::HTTPS => "https",
		}
	}
}

/// A parsed endpoint: scheme plus authority (`host:port`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {

	Scheme:Scheme,

	Authority:String,
}

impl Endpoint {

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
						"http" => Scheme::HTTP,

						"https" => Scheme::HTTPS,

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

			None => (Scheme::HTTP, Text),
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

	/// The scheme.
	pub fn Scheme(&self) -> Scheme { self.Scheme }

	/// The authority (`host:port`).
	pub fn Authority(&self) -> &str { &self.Authority }

	/// The URL handed to the tonic channel builder.
	pub fn URL(&self) -> String {
		format!("{}://{}", self.Scheme.AsStr(), self.Authority)
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn ABareAuthorityIsPlaintext() {
		let Parsed = Endpoint::Parse("[::1]:50052").expect("parses");

		assert_eq!(Parsed.Scheme(), Scheme::HTTP);

		assert_eq!(Parsed.Authority(), "[::1]:50052");

		assert_eq!(Parsed.URL(), "http://[::1]:50052");
	}

	#[test]
	fn AnExplicitSchemeIsHonoured() {
		let Parsed =
			Endpoint::Parse("https://example.test:443").expect("parses");

		assert_eq!(Parsed.Scheme(), Scheme::HTTPS);

		assert_eq!(Parsed.URL(), "https://example.test:443");
	}

	#[test]
	fn ATypoedSchemeIsRefused() {
		assert!(Endpoint::Parse("htps://example.test:443").is_err());

		assert!(Endpoint::Parse("ftp://example.test").is_err());
	}

	#[test]
	fn AnEmptyEndpointIsRefused() {
		assert!(Endpoint::Parse("").is_err());
	}

	#[test]
	fn WhitespaceIsRefused() {
		assert!(Endpoint::Parse(" http://a:1").is_err());

		assert!(Endpoint::Parse("http://a:1 ").is_err());
	}

	#[test]
	fn AnOversizeEndpointIsRefused() {
		assert!(
			Endpoint::Parse(&format!("http://{}", "a".repeat(300))).is_err()
		);
	}

	#[test]
	fn APathIsRefused() {
		assert!(Endpoint::Parse("http://a:1/path").is_err());
	}

	#[test]
	fn AnEmptyAuthorityIsRefused() {
		assert!(Endpoint::Parse("http://").is_err());
	}
}
