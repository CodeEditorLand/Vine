//! # Vine::Server::Notification::UI::StatusBar::StatusBarMessage: `statusBar.message`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `text` (default `""`) and `hideAfter`
//!   (numeric or JSON null), emits `sky://statusbar/set-message` with `{ text,
//!   hideAfter }`, and logs the text length.
//!
//! ## Limits
//!
//! - Does not refuse missing fields: a missing or non-string `text` defaults to
//!   `""` and a missing or non-numeric `hideAfter` becomes null (mechanism:
//!   `V!` `Or`/`Numbered`).
//! - Does not validate `text` or `hideAfter`; the payload is normalised and
//!   forwarded.

/// Handle `statusBar.message`, emitted when an extension calls
/// `vscode.window.setStatusBarMessage` (one-shot text, optional auto-hide).
///
/// Emits `sky://statusbar/set-message` with `text` (default empty) and
/// `hideAfter` (null when absent).
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://statusbar/set-message",
		json!({
			"hideAfter": V!(Parameter |> Key("hideAfter") |> Numbered),
			"text": Text,
		}),
	);

	dev_log!("grpc", "[StatusBar] message len={}", Text.len());
}

use serde_json::{Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
