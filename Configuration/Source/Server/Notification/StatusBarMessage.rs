//! Extension Host → `statusBar.message` notification.
//! Emitted when an extension calls `vscode.window.setStatusBarMessage`
//! (one-shot text, optional auto-hide). Canonical channel is
//! `sky://statusbar/set-message`.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `statusBar.message` Emitted when an extension calls
/// `vscode.window.setStatusBarMessage` (one-shot text, optional auto-hide).
/// Canonical channel is `sky://statusbar/set-message`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Text = T!(Texted(Parameter, "text", ""));

	let HideAfter = T!(Parameter |> Key("hideAfter") |> Numbered);

	Host.EmitToRenderer(
		"sky://statusbar/set-message",
		json!({
			"text": Text,
			"hideAfter": HideAfter,
		}),
	);

	dev_log!("grpc", "[StatusBar] message len={}", Text.len());
}
