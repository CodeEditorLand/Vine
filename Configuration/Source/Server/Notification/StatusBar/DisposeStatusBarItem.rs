//! # Vine::Server::Notification::UI::StatusBar::DisposeStatusBarItem: `disposeStatusBarItem`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `id` and emits
//!   `sky://statusbar/dispose-entry` with `{"id": <ID>}` so the Sky shim
//!   removes the DOM node.
//! - Refuses a missing or empty `id`: logs `dispose skip: missing id` and
//!   returns without emitting (`if`).
//!
//! ## Limits
//!
//! - Does not confirm the item existed in the renderer; the emit is
//!   fire-and-forget.

/// Handle `disposeStatusBarItem`, forwarding it onto
/// `sky://statusbar/dispose-entry` so the Sky shim removes the DOM node.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let ID = V!(Parameter |> Key("id") |> Texted |> Or(""));

	if ID.is_empty() {
		dev_log!("grpc", "[StatusBar] dispose skip: missing id");

		return;
	}

	Host.EmitToRenderer("sky://statusbar/dispose-entry", json!({ "id": ID }));

	dev_log!("grpc", "[StatusBar] dispose id={}", ID);
}

use serde_json::{Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
