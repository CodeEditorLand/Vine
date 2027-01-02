//! # Vine::Server::Notification::UI::Webview::WebviewPostMessage: `webview.postMessage`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `Parameter` unchanged on
//!   `sky://webview/post-message` and logs `handle` (default `"?"`).
//!
//! ## Limits
//!
//! - Does not refuse a missing or non-string `handle`: it logs `"?"` and still
//!   forwards the payload (mechanism: `V!` `Or("?")`).
//! - Does not validate or reshape the payload; the Sky bridge relays into the
//!   webview DOM container keyed on `{ handle, message }`.
//! - Uses `sky://webview/post-message`; `WebviewLifecycle` maps the same method
//!   name to `sky://webview/postMessage`.

/// Handle `webview.postMessage`, emitted when an extension calls
/// `WebviewPanel.webview.postMessage(...)`.
///
/// Stock VS Code delivers this as a DOM `message` event inside the webview
/// iframe; Land emits on `sky://webview/post-message` and lets the Sky bridge
/// relay into the specific webview DOM container keyed on
/// `{ handle, message }`.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	Host.EmitToRenderer("sky://webview/post-message", Parameter.clone());

	dev_log!(
		"grpc",
		"[Webview] postMessage handle={}",
		V!(Parameter |> Key("handle") |> Texted |> Or("?"))
	);
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
