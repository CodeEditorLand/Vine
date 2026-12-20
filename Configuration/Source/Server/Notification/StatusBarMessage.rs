//! # Vine::Server::Notification::StatusBarMessage: `statusBar.message`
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

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handle `statusBar.message`, emitted when an extension calls
/// `vscode.window.setStatusBarMessage` (one-shot text, optional auto-hide).
///
/// Emits `sky://statusbar/set-message` with `text` (default empty) and
/// `hideAfter` (null when absent).
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	let HideAfter = V!(Parameter |> Key("hideAfter") |> Numbered);

	Host.EmitToRenderer(
		"sky://statusbar/set-message",

		json!({
			"hideAfter": HideAfter,
			"text": Text,
		}),
	);

	dev_log!("grpc", "[StatusBar] message len={}", Text.len());
}
