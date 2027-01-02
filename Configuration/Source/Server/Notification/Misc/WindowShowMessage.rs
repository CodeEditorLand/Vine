//! # Vine::Server::Notification::Actions::Misc::WindowShowMessage: `window.showMessage`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: logs `message` (default `""`) and emits
//!   `Parameter` unchanged on `sky://notification/show`.
//!
//! ## Limits
//!
//! - Does not refuse a missing or non-string `message`: it logs as empty and
//!   still emits the payload (mechanism: `V!` `Or("")`).
//! - Fire-and-forget: does not await a button selection; that is the
//!   capitalised `Window.ShowMessage` round-trip request.
//! - Does not validate the payload shape.

/// Handle `window.showMessage`, the fire-and-forget toast notification.
///
/// Distinct from `Window.ShowMessage` (capitalised, round-trip request); this
/// form does not wait for a button selection.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	dev_log!(
		"grpc",
		"[WindowShowMessage] message={:?}",
		V!(Parameter |> Key("message") |> Texted |> Or(""))
	);

	Host.EmitToRenderer("sky://notification/show", Parameter.clone());
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
