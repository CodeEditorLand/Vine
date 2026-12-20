//! # Vine::Server::Notification::OpenExternal: `openExternal`
//!
//! ## Contract
//!
//! - `Policy(<URI>) -> Result<(), String>`: accepts only a non-empty URI of at
//!   most `MaxURIBytes` bytes with a non-empty scheme and body, a scheme in
//!   `AllowedSchemes`, and - for `http`/`https` - a parseable `http::Uri` with
//!   an authority.
//! - `Fn(<Host>, <Parameter>)`: reads `uri`, validates it with `Policy`, asks
//!   the embedder through `VineHost::AuthorizeExternalURI`, and only then hands
//!   the URI to `open::that` on a blocking task.
//! - Refuses an empty URI, a URI without a scheme or body, an over-long URI, a
//!   scheme outside `AllowedSchemes`, an `http`/`https` URI without authority
//!   (`Policy`, `Result`) and a URI the embedder does not authorize (`if`).
//!
//! ## Limits
//!
//! - Does not inspect the path or host, and does not guarantee the OS launch
//!   succeeded: the `open::that` outcome is logged, not returned.
//!
//! Because: the allowlist makes the accepted schemes a declaration and the host
//! hook gives the embedder a consent point; before it, any non-empty string was
//! handed to the opener.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// The schemes this atom will hand to the OS.
pub const AllowedSchemes:&[&str] = &["http", "https", "mailto", "vscode"];

/// The longest URI accepted, in bytes.
pub const MaxURIBytes:usize = 4096;

/// Validate an external URI against the declared policy.
///
/// # Errors
///
/// Returns the refusal reason when `URI` is empty, longer than [`MaxURIBytes`],
/// lacks a scheme or a body, uses a scheme outside [`AllowedSchemes`], or is an
/// `http`/`https` URI without an authority.
pub fn Policy(URI:&str) -> Result<(), String> {

	if URI.is_empty() {
		return Err("uri is empty".to_string());
	}

	if URI.len() > MaxURIBytes {
		return Err(format!("uri exceeds {} bytes", MaxURIBytes));
	}

	let (Scheme, Rest) =
		V!(URI.split_once(':') |> Require("uri has no scheme"))?;

	if Scheme.is_empty() || Rest.is_empty() {
		return Err("uri has an empty scheme or body".to_string());
	}

	V!(Guard(
		AllowedSchemes.contains(&Scheme),

		format!("scheme '{}' is not allowed", Scheme)
	));

	// The web schemes must carry an authority; the opaque schemes need not.
	if matches!(Scheme, "http" | "https") {
		let Parsed =
			V!(URI.parse::<http::Uri>() |> Context("uri is not parseable"))?;

		if Parsed.authority().is_none() {
			return Err("web uri has no authority".to_string());
		}
	}

	Ok(())
}

/// Handles `openExternal`: validate, authorize, then launch off the runtime.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let URI = V!(Parameter |> Key("uri") |> Texted |> Or(""));

	match Policy(URI) {
		Err(Reason) => {
			dev_log!(
				"grpc",

				"warn: [OpenExternal] refused uri={} reason={}",

				URI,

				Reason
			);

			return;
		},

		Ok(_) => {},
	}

	if !Host.AuthorizeExternalURI(URI) {
		dev_log!(
			"grpc",

			"warn: [OpenExternal] refused uri={} reason=host did not \
			 authorize it",
			URI
		);

		return;
	}

	let Owned = URI.to_string();

	match tokio::task::spawn_blocking(move || open::that(&Owned)).await {
		Ok(Ok(())) => dev_log!("grpc", "[OpenExternal] uri={} ok", URI),

		Ok(Err(Error)) => {
			dev_log!("grpc", "[OpenExternal] uri={} err={}", URI, Error)
		},

		Err(JoinError) => {
			dev_log!(
				"grpc",

				"[OpenExternal] uri={} join err={}",

				URI,

				JoinError
			)
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn AllowedSchemesPass() {
		for URI in [
			"https://example.test/a",

			"http://example.test",

			"mailto:someone@example.test",

			"vscode:extension/foo.bar",
		] {
			assert!(Policy(URI).is_ok(), "{}", URI);
		}
	}

	#[test]
	fn AnEmptyURIIsRefused() {
		assert!(Policy("").is_err());
	}

	#[test]
	fn AUrilessSchemeIsRefused() {
		assert!(Policy("example.test").is_err());
	}

	#[test]
	fn AnUnlistedSchemeIsRefused() {
		assert!(Policy("file:///etc/passwd").is_err());

		assert!(Policy("ssh://host").is_err());
	}

	#[test]
	fn AnOversizeURIIsRefused() {
		let Long = format!("https://example.test/{}", "a".repeat(MaxURIBytes));

		assert!(Policy(&Long).is_err());
	}
}
