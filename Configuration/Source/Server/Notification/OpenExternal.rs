//! Extension Host `openExternal` notification - extension called
//! `vscode.env.openExternal(uri)`.
//!
//! ## What this is
//!
//! Validates the URI against a declared scheme allowlist, asks the embedder for
//! authorization through [`crate::Host::VineHost::AuthorizeExternalURI`], and
//! only then hands it to the platform opener on a blocking task.
//!
//! ## Why it exists
//!
//! The old body called `open::that` for any non-empty string. A peer could ask
//! the host to launch an arbitrary scheme, and the result was logged but not
//! observed. The allowlist makes the accepted schemes a declaration; the host
//! hook gives the embedder a consent point.
//!
//! ## What it refuses
//!
//! - An empty URI, a URI without a scheme, an over-long URI, or a scheme
//!   outside [`AllowedSchemes`].
//! - A URI the embedder does not authorize.
//! - A blocking launch on the async runtime: `open::that` runs on a blocking
//!   task and its outcome is logged.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// The schemes this atom will hand to the OS.
pub const AllowedSchemes:&[&str] = &["http", "https", "mailto", "vscode"];

/// The longest URI accepted, in bytes.
pub const MaxURIBytes:usize = 4096;

/// Validate an external URI against the declared policy.
pub fn Policy(URI:&str) -> Result<(), String> {
	if URI.is_empty() {
		return Err("uri is empty".to_string());
	}

	if URI.len() > MaxURIBytes {
		return Err(format!("uri exceeds {} bytes", MaxURIBytes));
	}

	let (Scheme, Rest) =
		URI.split_once(':').ok_or_else(|| "uri has no scheme".to_string())?;

	if Scheme.is_empty() || Rest.is_empty() {
		return Err("uri has an empty scheme or body".to_string());
	}

	if !AllowedSchemes.contains(&Scheme) {
		return Err(format!("scheme '{}' is not allowed", Scheme));
	}

	// The web schemes must carry an authority; the opaque schemes need not.
	if matches!(Scheme, "http" | "https") {
		let Parsed = URI
			.parse::<http::Uri>()
			.map_err(|Error| format!("uri is not parseable: {}", Error))?;

		if Parsed.authority().is_none() {
			return Err("web uri has no authority".to_string());
		}
	}

	Ok(())
}

/// Handles `openExternal`: validate, authorize, then launch off the runtime.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let URI = (Parameter)
		.get("uri")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

	if let Err(Reason) = Policy(URI) {
		dev_log!(
			"grpc",
			"warn: [OpenExternal] refused uri={} reason={}",
			URI,
			Reason
		);

		return;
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
