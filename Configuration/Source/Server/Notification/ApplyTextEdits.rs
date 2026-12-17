//! # Vine::Server::Notification::ApplyTextEdits: `window.applyTextEdits`
//!
//! ## What this is
//!
//! Handles `window.applyTextEdits` (from `editor.edit(...)`), logs the URI and
//! edit count and emits `sky://editor/apply-text-edits` so Sky applies them
//! through `editor.executeEdits`.
//!
//! ## What it refuses
//!
//! - An empty URI or zero edits: returns without emitting.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : → `window.applyTextEdits` Emitted when an extension calls
/// `editor.edit(editBuilder => {...})`. Cocoon's TextEditor shim collects the
/// edits and sends them here. Mountain relays `sky://editor/apply-text-edits`
/// so Sky can apply them via `ICodeEditorService.listCodeEditors()` →
/// `editor.executeEdits(...)`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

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
