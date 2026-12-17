//! # Vine::Server::Notification::WindowShowMessage: `window.showMessage`
//!
//! ## What this is
//!
//! Handles the fire-and-forget `window.showMessage` notification (distinct
//! from the capitalised round-trip request) and emits it on
//! `sky://notification/show`.
//!
//! ## What it refuses
//!
//! - Nothing locally: no button selection is awaited; a missing message logs as
//!   empty.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : `window.showMessage` notification: fire-and-forget toast. Distinct
/// from `Window.ShowMessage` (capitalised, round-trip request); this is the
/// notification form that does not wait for a button selection..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	dev_log!(
		"grpc",

		"[WindowShowMessage] message={:?}",

		V!(Parameter |> Key("message") |> Texted |> Or(""))
	);

	Host.EmitToRenderer("sky://notification/show", Parameter.clone());
}
