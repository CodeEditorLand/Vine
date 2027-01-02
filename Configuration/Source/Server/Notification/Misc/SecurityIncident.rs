//! # Vine::Server::Notification::Actions::Misc::SecurityIncident: `security.incident`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: re-emits `<Parameter>` unchanged on
//!   `sky://security/incident` and logs `type`, `severity` and `extensionId`
//!   (each `?` when absent or not text).
//!
//! ## Limits
//!
//! - Does not record, rate-limit or act on the incident; it only logs and
//!   forwards it.

/// Handles `security.incident` by re-emitting the payload on
/// `sky://security/incident` and logging its type, severity and extension id.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	Host.EmitToRenderer("sky://security/incident", Parameter.clone());

	dev_log!(
		"grpc",
		"warn: [Security] incident type={} severity={} ext={}",
		V!(Parameter |> Key("type") |> Texted |> Or("?")),
		V!(Parameter |> Key("severity") |> Texted |> Or("?")),
		V!(Parameter |> Key("extensionId") |> Texted |> Or("?"))
	);
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
