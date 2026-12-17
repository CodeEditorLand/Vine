//! # Vine::Server::Notification::SetLanguageConfiguration: `set_language_configuration`
//!
//! ## What this is
//!
//! Handles the `set_language_configuration` notification (brackets, indent
//! rules, word pattern, comments) and forwards it on
//! `sky://language/configure` for Monaco's `setLanguageConfiguration`.
//!
//! ## What it refuses
//!
//! - Nothing locally: a missing language id logs as `?`.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : → `set_language_configuration` Carries brackets / indent rules /
/// word-pattern / comments. Forwarded on `sky://language/configure`; Monaco's
/// config side reads the payload and calls
/// `monaco.languages.setLanguageConfiguration(...)`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	Host.EmitToRenderer("sky://language/configure", Parameter.clone());

	dev_log!(
		"grpc",

		"[Language] configure id={}",

		V!(Parameter |> Key("languageId") |> Texted |> Or("?"))
	);
}
