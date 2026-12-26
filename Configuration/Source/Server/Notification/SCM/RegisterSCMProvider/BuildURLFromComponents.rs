//! # Vine::Server::Notification::SCM::RegisterSCMProvider::BuildURLFromComponents: URI rebuild
//!
//! ## Contract
//!
//! - `Fn(<O>) -> Option<String>`: rebuilds a full URL string from a VS Code
//!   `URIComponents` JSON object (`{ scheme, authority, path, query, fragment
//!   }`); returns `None` when the scheme field is absent or empty.
//!
//! ## Limits
//!
//! - Does not percent-encode any component.

/// Rebuilds a full URL string from a VS Code `URIComponents` JSON object
/// (`{ scheme, authority, path, query, fragment }`). Returns `None` when
/// the scheme field is absent or empty.
pub(super) fn Fn(O:&serde_json::Map<String, Value>) -> Option<String> {

	let Scheme = V!(O |> Key("scheme") |> Texted)?;

	if Scheme.is_empty() {
		return None;
	}

	let Authority = V!(O |> Key("authority") |> Texted |> Or(""));

	let Path = V!(O |> Key("path") |> Texted |> Or(""));

	let Query = V!(O |> Key("query") |> Texted |> Or(""));

	let Fragment = V!(O |> Key("fragment") |> Texted |> Or(""));

	let mut URL = format!("{}://{}{}", Scheme, Authority, Path);

	if !Query.is_empty() {
		URL.push('?');

		URL.push_str(Query);
	}

	if !Fragment.is_empty() {
		URL.push('#');

		URL.push_str(Fragment);
	}

	Some(URL)
}

use serde_json::Value;
