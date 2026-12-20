//! # Vine::Server::Notification::ProgressStart: `progress.start`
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

use serde_json::{Value, json};

use crate::Host::VineHost;

/// Handles `progress.start` by emitting `sky://notification/progress-begin`
/// with the handle, title and cancellable flag.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Handle = V!(Parameter |> Key("handle") |> Texted |> Or(""));

	let Title = V!(Parameter |> Key("title") |> Texted |> Or(""));

	let Cancellable =
		V!(Parameter |> Key("cancellable") |> Flagged |> Or(false));

	Host.EmitToRenderer(
		"sky://notification/progress-begin",

		json!({
			"cancellable": Cancellable,
			"id": Handle,
			"title": Title,
		}),
	);
}
