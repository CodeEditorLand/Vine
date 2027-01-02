//! # Vine::Server::Notification::UI::StatusBar::SetStatusBarText: `setStatusBarText`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `sky://statusbar/set-entry` with `{ "id":
//!   <ID>, "text": <Text>, "tooltip": <Tooltip> }`, each defaulting to `""`,
//!   and logs the id and text length.
//!
//! ## Limits
//!
//! - Does not distinguish an absent `tooltip` from an empty one: both become
//!   `""`.
//! - Does not emit the typed `statusBar.update` shape; only this text-only
//!   entry shape.

/// Handles `setStatusBarText` by emitting `sky://statusbar/set-entry` with the
/// id, text and tooltip.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let ID = V!(Parameter |> Key("id") |> Texted |> Or(""));

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://statusbar/set-entry",
		json!({
			"id": ID,
			"text": Text,
			"tooltip": V!(Parameter |> Key("tooltip") |> Texted |> Or("")),
		}),
	);

	dev_log!("grpc", "[StatusBar] set-text id={} len={}", ID, Text.len());
}

use serde_json::{Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
