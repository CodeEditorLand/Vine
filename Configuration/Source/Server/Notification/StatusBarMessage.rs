//! # Vine::Server::Notification::StatusBarMessage: `statusBar.message`
//!
//! ## What this is
//!
//! Handles the `statusBar.message` notification (one-shot text with optional
//! `hideAfter`) and emits on `sky://statusbar/set-message`.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing text defaults to empty and missing `hideAfter` to
//!   null.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `statusBar.message` Emitted when an extension calls
/// `vscode.window.setStatusBarMessage` (one-shot text, optional auto-hide).
/// Canonical channel is `sky://statusbar/set-message`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	let HideAfter = V!(Parameter |> Key("hideAfter") |> Numbered);

	Host.EmitToRenderer(
		"sky://statusbar/set-message",

		json!({
			"text": Text,
			"hideAfter": HideAfter,
		}),
	);

	dev_log!("grpc", "[StatusBar] message len={}", Text.len());
}
