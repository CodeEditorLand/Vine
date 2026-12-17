//! # Vine::Server::Notification::DisposeStatusBarItem: `disposeStatusBarItem`
//!
//! ## What this is
//!
//! Handles the `disposeStatusBarItem` notification and emits
//! `sky://statusbar/dispose-entry` with the item id so the Sky shim removes
//! the DOM node.
//!
//! ## What it refuses
//!
//! - A missing id: logs "dispose skip: missing id" and returns without
//!   emitting.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `disposeStatusBarItem` Forwarded onto
/// `sky://statusbar/dispose-entry` so the Sky shim removes the DOM node..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let ID = V!(Parameter |> Key("id") |> Texted |> Or(""));

	if ID.is_empty() {
		dev_log!("grpc", "[StatusBar] dispose skip: missing id");

		return;
	}

	Host.EmitToRenderer("sky://statusbar/dispose-entry", json!({ "id": ID }));

	dev_log!("grpc", "[StatusBar] dispose id={}", ID);
}
