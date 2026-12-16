//! Extension Host → `set_language_configuration` notification.
//! Carries brackets / indent rules / word-pattern / comments.
//! Forwarded on `sky://language/configure`; Monaco's config side reads
//! the payload and calls `monaco.languages.setLanguageConfiguration(...)`.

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
		(Parameter)
			.get("languageId")
			.and_then(::serde_json::Value::as_str)
			.unwrap_or("?")
	);
}
