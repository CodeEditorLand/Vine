//! # Vine::Server::Notification::UI::Progress::ProgressStart: `progress.start`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `sky://notification/progress-begin` with
//!   `{ "id": <Handle>, "title": <Title>, "cancellable": <Cancellable> }`,
//!   reading `handle` and `title` as text (default `""`) and `cancellable` as a
//!   flag (default `false`).
//!
//! ## Limits
//!
//! - Does not track handles: a missing field defaults to empty/false and is
//!   still emitted.

/// Handles `progress.start` by emitting `sky://notification/progress-begin`
/// with the handle, title and cancellable flag.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Handle = V!(Parameter |> Key("handle") |> Texted |> Or(""));

	let Title = V!(Parameter |> Key("title") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://notification/progress-begin",
		json!({
			"cancellable": V!(Parameter |> Key("cancellable") |> Flagged |> Or(false)),
			"id": Handle,
			"title": Title,
		}),
	);
}

use serde_json::{Value, json};

use crate::Host::VineHost::HostVineHost as VineHost;
