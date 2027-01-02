//! # Vine::Server::Notification::UI::Decoration::ApplyTextEdits: `window.applyTextEdits`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: logs the `uri` and the `edits` count, then
//!   emits `sky://editor/apply-text-edits` carrying `Parameter` unchanged so
//!   Sky applies the edits through `editor.executeEdits`.
//! - Refuses an empty or missing `uri`, and a missing or empty `edits` array:
//!   the guard returns before any emit (`if`).
//!
//! ## Limits
//!
//! - Does not validate the edits or their ranges; the payload is forwarded as
//!   received.

/// Handle `window.applyTextEdits`, emitted when an extension calls
/// `editor.edit(editBuilder => {...})`.
///
/// Cocoon's `TextEditor` shim collects the edits and sends them here; Mountain
/// relays `sky://editor/apply-text-edits` so Sky applies them through
/// `editor.executeEdits`. A missing `uri` or zero edits returns without
/// emitting.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let URI = V!(Parameter |> Key("uri") |> Texted |> Or("") |> Genic);

	let EditCount = V!(Parameter
		|> Key("edits")
		|> Listed
		|> Map(|A| A.len())
		|> Or(0));

	dev_log!("model", "[ApplyTextEdits] uri={} edits={}", URI, EditCount);

	if URI.is_empty() || EditCount == 0 {
		return;
	}

	Host.EmitToRenderer("sky://editor/apply-text-edits", Parameter.clone());
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
