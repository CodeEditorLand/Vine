//! # Client::Contract::Endpoint::Endpoint: one typed endpoint, parsed once
//!
//! ## Contract
//!
//! - `Struct::Parse(<Text>) -> Result<Struct, VineError>`: accepts `host:port`,
//!   `http://host:port` and `https://host:port`; a bare authority defaults to
//!   `Scheme::EndpointSchemeEnum::HTTP`.
//! - `Struct::URL() -> String`: renders `scheme://authority`.
//! - Refuses an empty string, a string longer than 256 bytes, whitespace, a
//!   scheme other than `http`/`https`, an empty authority, and an authority
//!   carrying a path (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not resolve or validate the host or port; any non-empty authority
//!   without `/` is accepted.

/// A parsed endpoint: scheme plus authority (`host:port`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointEndpoint {
	Scheme: Scheme::EndpointSchemeEnum,

	Authority: String,
}

pub mod Authority;

pub mod Parse;

pub mod SchemeAccess;

pub mod URL;

#[cfg(test)]
mod Tests {
	#[test]
	fn ABareAuthorityIsPlaintext() {
		let Parsed = EndpointEndpoint::Parse("[::1]:50052").expect("parses");

		assert_eq!(Parsed.Scheme(), Scheme::EndpointSchemeEnum::HTTP);

		assert_eq!(Parsed.Authority(), "[::1]:50052");

		assert_eq!(Parsed.URL(), "http://[::1]:50052");
	}

	#[test]
	fn AnExplicitSchemeIsHonoured() {
		let Parsed = EndpointEndpoint::Parse("https://example.test:443")
			.expect("parses");

		assert_eq!(Parsed.Scheme(), Scheme::EndpointSchemeEnum::HTTPS);

		assert_eq!(Parsed.URL(), "https://example.test:443");
	}

	#[test]
	fn ATypoedSchemeIsRefused() {
		assert!(EndpointEndpoint::Parse("htps://example.test:443").is_err());

		assert!(EndpointEndpoint::Parse("ftp://example.test").is_err());
	}

	#[test]
	fn AnEmptyEndpointIsRefused() {
		assert!(EndpointEndpoint::Parse("").is_err());
	}

	#[test]
	fn WhitespaceIsRefused() {
		assert!(EndpointEndpoint::Parse(" http://a:1").is_err());

		assert!(EndpointEndpoint::Parse("http://a:1 ").is_err());
	}

	#[test]
	fn AnOversizeEndpointIsRefused() {
		assert!(
			EndpointEndpoint::Parse(&format!("http://{}", "a".repeat(300)))
				.is_err()
		);
	}

	#[test]
	fn APathIsRefused() {
		assert!(EndpointEndpoint::Parse("http://a:1/path").is_err());
	}

	#[test]
	fn AnEmptyAuthorityIsRefused() {
		assert!(EndpointEndpoint::Parse("http://").is_err());
	}

	use super::{super::Scheme, *};
}

use super::Scheme;
