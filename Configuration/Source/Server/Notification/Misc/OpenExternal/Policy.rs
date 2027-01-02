//! # Vine::Server::Notification::Actions::Misc::OpenExternal::Policy: URI policy
//!
//! ## Contract
//!
//! - `Fn(<URI>) -> Result<(), String>`: accepts only a non-empty URI of at most
//!   `MaxURIBytes::Const` bytes with a non-empty scheme and body, a scheme in
//!   `Common::URI::Scheme::Capability::OpenExternal`, and - for `http`/`https`
//!   - a parseable `http::Uri` with an authority.
//!
//! ## Limits
//!
//! - Does not inspect the path or host.

/// Validate an external URI against the declared policy.
///
/// # Errors
///
/// Returns the refusal reason when `URI` is empty, longer than
/// `MaxURIBytes::Const`, lacks a scheme or a body, uses a scheme outside
/// `Common::URI::Scheme::Capability::OpenExternal`, or is an `http`/`https`
/// URI without an authority.
pub fn Fn(URI: &str) -> Result<(), String> {
	if URI.is_empty() {
		return Err("uri is empty".to_string());
	}

	if URI.len() > MaxURIBytes::Const {
		return Err(format!("uri exceeds {} bytes", MaxURIBytes::Const));
	}

	let (Scheme, Rest) =
		V!(URI.split_once(':') |> Require("uri has no scheme"))?;

	if Scheme.is_empty() || Rest.is_empty() {
		return Err("uri has an empty scheme or body".to_string());
	}

	V!(Guard(
		Common::URI::Scheme::Capability::OpenExternal(Scheme),
		format!("scheme '{}' is not allowed", Scheme)
	));

	// The web schemes must carry an authority; the opaque schemes need not.
	if Scheme.eq_ignore_ascii_case("http")
		|| Scheme.eq_ignore_ascii_case("https")
	{
		if V!(URI.parse::<http::Uri>() |> Context("uri is not parseable"))?
			.authority()
			.is_none()
		{
			return Err("web uri has no authority".to_string());
		}
	}

	Ok(())
}

use super::MaxURIBytes;
