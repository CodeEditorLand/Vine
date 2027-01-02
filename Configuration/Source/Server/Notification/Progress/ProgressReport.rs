//! # Vine::Server::Notification::UI::Progress::ProgressReport: `progress.report`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `handle` and `message` (default `""`) and
//!   `increment` (number, default `0.0`) and enqueues one item with the host's
//!   renderer emitter.
//! - `MUST` merge queued items per `(owner, handle)` into one
//!   `sky://notification/progress-update` with `{ "id", "increment", "message"
//!   }` per `Window::Const` (16 ms) or batch ceiling (`1 MiB` / `4096` items).
//! - `MUST` keep the latest non-empty `message`: an empty one never overwrites
//!   a non-empty one, and `increment` values are summed.
//! - `MUST NOT` merge two emitters' updates: the group key includes the emitter
//!   identity (`Server::Notification::Actions::Support::Batch::OwnerKey::Fn`).
//!
//! ## Limits
//!
//! - A full or closed queue emits the single update inline instead of queueing
//!   it; no update is dropped.
//! - `increment` is read with `as_f64()`; a non-numeric value becomes `0.0`.
//!
//! Because: the git extension alone fires thousands of these per session; one
//! merged update per handle per window keeps that to one renderer event per
//! handle and no spawn per call.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

#[path = "ProgressReport/Channel.rs"]
pub mod Channel;

#[path = "ProgressReport/GetOrInitChannel.rs"]
pub mod GetOrInitChannel;

#[path = "ProgressReport/Item.rs"]
pub mod Item;

#[path = "ProgressReport/State.rs"]
pub mod State;

#[path = "ProgressReport/Window.rs"]
pub mod Window;

/// Handles `progress.report`: enqueue one item per call.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let ProgressHandle =
		V!(Parameter |> Key("handle") |> Texted |> Or("") |> Genic);

	let Message = V!(Parameter |> Key("message") |> Texted |> Or("") |> Genic);

	let Increment = V!(Parameter
		|> Key("increment")
		|> Map(|Each| Each.as_f64().unwrap_or(0.0))
		|> Or(0.0));

	let Ch = GetOrInitChannel::Fn();

	let Emitter = Host.RendererEmitter();

	let Item = Item::ProgressReportItemRow {
		Emitter: Emitter.clone(),

		Increment,

		Message: Message.clone(),

		ProgressHandle: ProgressHandle.clone(),
	};

	if Ch.Sender.try_send(Item).is_err() {
		// Bounded queue full or flusher gone: emit this update inline so the
		// progress bar still moves.
		Emitter.Emit(
			"sky://notification/progress-update",
			json!({
				"id": ProgressHandle,
				"increment": Increment,
				"message": Message,
			}),
		);

		dev_log!(
			"sky-emit",
			"warn: [ProgressReport] queue full/closed; emitted inline handle={}",
			ProgressHandle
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
