//! # Vine::Server::Notification::Actions::Command::RegisterCommand: `registerCommand`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `commandId` and `kind` (default
//!   `"command"`); when `commandId` is non-empty, inserts a proxied command
//!   into the embedder registry via `VineHost::RegisterCommandInRegistry` with
//!   sidecar `"cocoon-main"`, then enqueues a descriptor for batched emit.
//! - `MUST` drop an empty `commandId` (logged) before any registration or
//!   enqueue (mechanism: early return).
//! - `MUST` emit queued descriptors as one `sky://command/register` with `{
//!   "commands": [...] }` per owner per `Window::Const` (16 ms) or batch
//!   ceiling (`1 MiB` / `4096` items), preserving enqueue order.
//! - `MUST` emit everything queued before a `Barrier` item before processing
//!   later items.
//! - `MUST NOT` merge two emitters' descriptors: groups are keyed by emitter
//!   identity.
//! - `FlushBarrier::Fn()`: enqueues a `Barrier` item so an unregister event
//!   cannot overtake a queued registration.
//!
//! ## Limits
//!
//! - `FlushBarrier` returns immediately; the barrier is asynchronous, so
//!   ordering holds only within this queue, not against the caller's
//!   synchronous `UnregisterCommandInRegistry` call.
//! - A full or closed queue emits the registration inline as a one-command
//!   `sky://command/register` instead of queueing it, and drops a `Barrier`
//!   with a logged warning (the queue is already saturating the flusher).
//!
//! Because: the synchronous insert lets `commands.executeCommand` route back
//! to the Extension Host immediately; the coalescer keeps extension boot from
//! firing one renderer event per registration.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` and
//! `FlushBarrier`, so it lives here rather than at its own address.

#[path = "RegisterCommand/Channel.rs"]
pub mod Channel;

#[path = "RegisterCommand/FlushBarrier.rs"]
pub mod FlushBarrier;

#[path = "RegisterCommand/FlushGroups.rs"]
pub mod FlushGroups;

#[path = "RegisterCommand/GetOrInitChannel.rs"]
pub mod GetOrInitChannel;

#[path = "RegisterCommand/State.rs"]
pub mod State;

#[path = "RegisterCommand/Window.rs"]
pub mod Window;

/// Handles `registerCommand`: register synchronously, then queue for the
/// batched Sky emit.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let CommandID = V!(Parameter |> Key("commandId") |> Texted |> Or(""));

	dev_log!("command-register", "[RegisterCommand] id={}", CommandID);

	if CommandID.is_empty() {
		return;
	}

	let Kind = V!(Parameter |> Key("kind") |> Texted |> Or("command") |> Genic);

	// Synchronous registry insert so executeCommand works immediately.
	Host.RegisterCommandInRegistry(CommandID, "cocoon-main");

	// Queue for batched Sky emit.
	let Ch = GetOrInitChannel::Fn();

	let Emitter = Host.RendererEmitter();

	let Descriptor =
		json!({ "commandId": CommandID, "id": CommandID, "kind": Kind });

	if Ch
		.Sender
		.try_send(Channel::Item::ChannelItemEnum::Registration {
			Descriptor: Descriptor.clone(),

			Emitter: Emitter.clone(),
		})
		.is_err()
	{
		Emitter.Emit(
			"sky://command/register",
			json!({ "commands": [Descriptor] }),
		);

		dev_log!(
			"commands",
			"warn: [RegisterCommand] queue full/closed; emitted inline id={}",
			CommandID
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
