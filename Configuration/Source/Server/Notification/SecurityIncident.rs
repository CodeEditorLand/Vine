//! # Vine::Server::Notification::SecurityIncident: `security.incident`
//!
//! ## What this is
//!
//! Handles the `security.incident` notification (Cocoon-side policy flagged a
//! breach), logs type/severity/extension and re-emits on
//! `sky://security/incident` for future listeners.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing fields log as `?`.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : `security.incident` notification: Cocoon-side security policy
/// flagged a breach (extension violated permission set, blocked filesystem
/// access, etc.). Land has no central security dashboard yet; the atom surfaces
/// the incident via `dev_log!` and re-emits on `sky://security/incident` for
/// future listeners..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	Host.EmitToRenderer("sky://security/incident", Parameter.clone());

	dev_log!(
		"grpc",

		"warn: [Security] incident type={} severity={} ext={}",

		V!(Parameter |> Key("type") |> Texted |> Or("?")),

		V!(Parameter |> Key("severity") |> Texted |> Or("?")),

		V!(Parameter |> Key("extensionId") |> Texted |> Or("?"))
	);
}
