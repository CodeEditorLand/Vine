//! # Vine::Server::Notification::UI::Webview::WebviewDispose: `webview.dispose`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `Parameter` unchanged on
//!   `sky://webview/dispose` and logs `handle` (default `"?"`).
//!
//! ## Limits
//!
//! - Does not refuse a missing or non-string `handle`: it logs `"?"` and still
//!   forwards the payload (mechanism: `V!` `Or("?")`).
//! - Does not tear down the DOM or unregister the handle itself; the Sky
//!   webview shim owns that.
//! - Does not validate the payload shape.

/// Handle `webview.dispose`, emitted when an extension disposes a webview panel
/// or the user closes the tab.
///
/// Sky's webview shim listens on `sky://webview/dispose` and tears down the DOM
/// container and unregisters the handle.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	Host.EmitToRenderer("sky://webview/dispose", Parameter.clone());

	dev_log!(
		"grpc",
		"[Webview] dispose handle={}",
		V!(Parameter |> Key("handle") |> Texted |> Or("?"))
	);
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
