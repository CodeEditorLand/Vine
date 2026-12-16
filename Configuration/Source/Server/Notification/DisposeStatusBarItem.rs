//! Extension Host → `disposeStatusBarItem` notification.
//! Forwarded onto `sky://statusbar/dispose-entry` so the Sky shim removes the
//! DOM node.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `disposeStatusBarItem` Forwarded onto
/// `sky://statusbar/dispose-entry` so the Sky shim removes the DOM node..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let ID = (Parameter)
		.get("id")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

	if ID.is_empty() {
		dev_log!("grpc", "[StatusBar] dispose skip: missing id");

		return;
	}

	Host.EmitToRenderer("sky://statusbar/dispose-entry", json!({ "id": ID }));

	dev_log!("grpc", "[StatusBar] dispose id={}", ID);
}
