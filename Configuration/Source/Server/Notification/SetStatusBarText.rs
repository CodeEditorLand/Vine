//! # Vine::Server::Notification::SetStatusBarText: `setStatusBarText`
//!
//! ## What this is
//!
//! Handles the text-only fast path `setStatusBarText` (distinct from the typed
//! `statusBar.update`) and forwards `{ id, text, tooltip }` onto
//! `sky://statusbar/set-entry`.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing fields default to empty.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `setStatusBarText` Pure text-only fast path for
/// `vscode.window.setStatusBarMessage(...)`. Distinct from the typed
/// `statusBar.update` notification (which carries colour/tooltip/command
/// fields). Forwards onto `sky://statusbar/set-entry`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let ID = V!(Parameter |> Key("id") |> Texted |> Or(""));

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	let Tooltip = V!(Parameter |> Key("tooltip") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://statusbar/set-entry",

		json!({
			"id": ID,
			"text": Text,
			"tooltip": Tooltip,
		}),
	);

	dev_log!("grpc", "[StatusBar] set-text id={} len={}", ID, Text.len());
}
