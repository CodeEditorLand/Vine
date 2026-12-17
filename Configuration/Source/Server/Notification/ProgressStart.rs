//! # Vine::Server::Notification::ProgressStart: `progress.start`
//!
//! ## What this is
//!
//! Handles the `progress.start` notification (top of every
//! `vscode.window.withProgress(...)` call) and normalises it onto
//! `sky://notification/progress-begin` with handle, title and cancellable flag.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing fields default to empty/false.

use serde_json::{Value, json};

use crate::Host::VineHost;

/// Handles : `progress.start` Fires at the top of every
/// `vscode.window.withProgress(...)` call. Normalised onto
/// `sky://notification/progress-begin`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Handle = V!(Parameter |> Key("handle") |> Texted |> Or(""));

	let Title = V!(Parameter |> Key("title") |> Texted |> Or(""));

	let Cancellable =
		V!(Parameter |> Key("cancellable") |> Flagged |> Or(false));

	Host.EmitToRenderer(
		"sky://notification/progress-begin",

		json!({
			"id": Handle,
			"title": Title,
			"cancellable": Cancellable,
		}),
	);
}
