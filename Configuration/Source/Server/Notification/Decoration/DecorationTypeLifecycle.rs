//! # Vine::Server::Notification::UI::Decoration::DecorationTypeLifecycle: decoration type create and dispose
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>)`: strips the `window.` prefix from
//!   `<MethodName>`, builds `sky://decoration/<suffix>` and enqueues one item
//!   carrying the host's renderer emitter, that channel and a clone of
//!   `<Parameter>`.
//! - `MUST` drop a `<MethodName>` without the `window.` prefix (logged) or with
//!   an empty suffix (mechanism: `match`/early return).
//! - `MUST` group queued items by `(owner, channel)` in first-seen order and
//!   emit one `sky://decoration/<suffix>` event with `{ "batch": [...] }` per
//!   group per `Window::Const` (16 ms) or batch ceiling (`4 MiB` / `4096`
//!   items).
//! - `MUST NOT` merge two emitters' payloads into one event: the group key
//!   includes the emitter identity.
//!
//! ## Limits
//!
//! - A full or closed queue emits the single payload inline as a one-item batch
//!   on its channel instead of queueing it; no payload is dropped.
//! - The 16 ms window bounds the wait of the first item; a batch also closes
//!   when its byte or item budget is reached.
//!
//! Because: a session issues hundreds of create and dispose calls; one
//! long-lived flusher per process keeps that to one task and a handful of
//! renderer events.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

#[path = "DecorationTypeLifecycle/Channel.rs"]
pub mod Channel;

#[path = "DecorationTypeLifecycle/GetOrInitChannel.rs"]
pub mod GetOrInitChannel;

#[path = "DecorationTypeLifecycle/Item.rs"]
pub mod Item;

#[path = "DecorationTypeLifecycle/State.rs"]
pub mod State;

#[path = "DecorationTypeLifecycle/Window.rs"]
pub mod Window;

/// Handles the decoration-type notifications: enqueue one item per call.
pub async fn Fn(Host: &dyn VineHost, MethodName: &str, Parameter: &Value) {
	let Suffix = V!(Let_Some(MethodName.strip_prefix("window."), Suffix, {
		dev_log!(
			"sky-emit",
			"warn: [DecorationTypeLifecycle] refused a method without the \
			 window. prefix: {}",
			MethodName
		);

		return;
	}));

	if Suffix.is_empty() {
		return;
	}

	let EventName = format!("sky://decoration/{}", Suffix);

	let Ch = GetOrInitChannel::Fn();

	let Emitter = Host.RendererEmitter();

	if Ch
		.Sender
		.try_send(Item::DecorationTypeLifecycleItemRow {
			Channel: EventName.clone(),

			Emitter: Emitter.clone(),

			Payload: Parameter.clone(),
		})
		.is_err()
	{
		Emitter.Emit(&EventName, json!({ "batch": [Parameter] }));

		dev_log!(
			"sky-emit",
			"warn: [DecorationTypeLifecycle] queue full/closed; emitted inline channel={}",
			EventName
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
