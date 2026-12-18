//! # Vine::Server::Notification::WebviewPostMessage: `webview.postMessage`
//!
//! ## What this is
//!
//! Handles the `webview.postMessage` notification (extension called
//! `WebviewPanel.webview.postMessage`) and emits on
//! `sky://webview/post-message` so the Sky bridge relays into the webview DOM
//! container keyed on `{ handle, message }`.
//!
//! ## What it refuses
//!
//! - Nothing locally: a missing handle logs as `?`.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : `webview.postMessage` notification: extension called
/// `WebviewPanel.webview.postMessage(...)`. Stock VS Code delivers this as a
/// DOM `message` event inside the webview iframe; Land emits on
/// `sky://webview/post-message` and lets the Sky bridge relay into the specific
/// webview DOM container keyed on `{ handle, message }`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	Host.EmitToRenderer("sky://webview/post-message", Parameter.clone());

	dev_log!(
		"grpc",
		"[Webview] postMessage handle={}",
		V!(Parameter |> Key("handle") |> Texted |> Or("?"))
	);
}
