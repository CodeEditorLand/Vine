//! # Vine::Server::Notification::UI::Progress::ProgressEnd: `progress.end`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `sky://notification/progress-end` with `{
//!   "id": <Handle> }`, where `<Handle>` is the `handle` field or `""`.
//!
//! ## Limits
//!
//! - Does not check that the handle exists: a missing one is emitted as `""`.

/// Handles `progress.end` by emitting `sky://notification/progress-end` with
/// the handle id.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	Host.EmitToRenderer(
		"sky://notification/progress-end",
		json!({ "id": V!(Parameter |> Key("handle") |> Texted |> Or("")) }),
	);
}

use serde_json::{Value, json};

use crate::Host::VineHost::HostVineHost as VineHost;
