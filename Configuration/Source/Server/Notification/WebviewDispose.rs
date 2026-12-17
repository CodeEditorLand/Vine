//! # Vine::Server::Notification::WebviewDispose: `webview.dispose`
//!
//! ## What this is
//!
//! Handles the `webview.dispose` notification (extension disposed a panel or
//! the user closed the tab) and emits on `sky://webview/dispose` so the Sky
//! shim tears down the DOM container and unregisters the handle.
//!
//! ## What it refuses
//!
//! - Nothing locally: a missing handle logs as `?`.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : `webview.dispose` notification: extension disposed a webview panel
/// or the user closed the tab. Sky's webview shim listens on
/// `sky://webview/dispose` and tears down the DOM container and unregisters the
/// handle..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	Host.EmitToRenderer("sky://webview/dispose", Parameter.clone());

	dev_log!(
		"grpc",

		"[Webview] dispose handle={}",

		V!(Parameter |> Key("handle") |> Texted |> Or("?"))
	);
}
