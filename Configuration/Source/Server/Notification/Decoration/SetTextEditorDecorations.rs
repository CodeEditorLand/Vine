//! # Vine::Server::Notification::UI::Decoration::SetTextEditorDecorations: `window.setTextEditorDecorations`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: clones `<Parameter>` and enqueues it with the
//!   host's renderer emitter.
//! - `MUST` collect for one `Window::Const` (16 ms) or batch ceiling (`4 MiB` /
//!   `4096` items) and emit one `sky://decoration/set-ranges` with `{ "batch":
//!   [...] }` per owner.
//! - `MUST NOT` merge two emitters' batches: groups are keyed by emitter
//!   identity (`Server::Notification::Actions::Support::Batch::OwnerKey::Fn`).
//!
//! ## Limits
//!
//! - A full or closed queue emits the single payload inline as a one-item batch
//!   instead of queueing it; no payload is dropped.
//! - A lone call flushes at the window, not on the next call.
//!
//! Because: the renderer emitter is captured per item as an
//! `Arc<dyn RendererEmitter>`, so the drain task never holds the host across
//! await points.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

#[path = "SetTextEditorDecorations/Channel.rs"]
pub mod Channel;

#[path = "SetTextEditorDecorations/GetOrInitChannel.rs"]
pub mod GetOrInitChannel;

#[path = "SetTextEditorDecorations/State.rs"]
pub mod State;

#[path = "SetTextEditorDecorations/Window.rs"]
pub mod Window;

/// Handles `window.setTextEditorDecorations`: hand the payload to the drain
/// task, or emit it inline when the bounded queue is full or closed.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Ch = GetOrInitChannel::Fn();

	let Emitter = Host.RendererEmitter();

	if Ch.Sender.try_send((Emitter.clone(), Parameter.clone())).is_err() {
		Emitter.Emit(
			"sky://decoration/set-ranges",
			json!({ "batch": [Parameter] }),
		);

		dev_log!(
			"sky-emit",
			"warn: [DecoSet] queue full/closed; emitted inline"
		);
	}
}

use serde_json::{Value, json};

use crate::{
	Host::{
		RendererEmitter::HostRendererEmitter as RendererEmitter,
		VineHost::HostVineHost as VineHost,
	},
	dev_log,
};
