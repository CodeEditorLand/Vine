//! # Vine::Server::Notification::Actions::Language::SetLanguageConfiguration: `set_language_configuration`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: re-emits `<Parameter>` unchanged on
//!   `sky://language/configure` and logs `languageId` (`?` when absent).
//!
//! ## Limits
//!
//! - Does not validate the configuration payload; whatever arrives is
//!   forwarded.

/// Handles `set_language_configuration` by re-emitting the payload on
/// `sky://language/configure` and logging the language id.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	Host.EmitToRenderer("sky://language/configure", Parameter.clone());

	dev_log!(
		"grpc",
		"[Language] configure id={}",
		V!(Parameter |> Key("languageId") |> Texted |> Or("?"))
	);
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
