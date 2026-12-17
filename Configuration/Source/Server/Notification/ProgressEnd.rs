//! # Vine::Server::Notification::ProgressEnd: `progress.end`
//!
//! ## What this is
//!
//! Handles the extension host `progress.end` notification, fired once per
//! `vscode.window.withProgress(...)` call when the task settles, and forwards
//! it to the renderer on `sky://notification/progress-end` with the handle id.
//!
//! ## What it refuses
//!
//! - A missing handle: defaults to the empty string; nothing is refused
//!   locally.

use serde_json::{Value, json};

use crate::Host::VineHost;

/// Handles : `progress.end` Fires once per `vscode.window.withProgress(...)`
/// call when the task settles. Forwarded onto
/// `sky://notification/progress-end`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Handle = V!(Parameter |> Key("handle") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://notification/progress-end",

		json!({ "id": Handle }),
	);
}
