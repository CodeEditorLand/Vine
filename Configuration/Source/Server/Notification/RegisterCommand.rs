//! # Vine::Server::Notification::RegisterCommand: `registerCommand`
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
//!   "commands": [...] }` per owner per `Window` (16 ms) or batch ceiling (`1
//!   MiB` / `4096` items), preserving enqueue order.
//! - `MUST` emit everything queued before a `Barrier` item before processing
//!   later items.
//! - `MUST NOT` merge two emitters' descriptors: groups are keyed by emitter
//!   identity.
//! - `FlushBarrier()`: enqueues a `Barrier` item so an unregister event cannot
//!   overtake a queued registration.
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

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};

use tokio::sync::mpsc::channel;

use crate::{
	Host::{RendererEmitter, VineHost},
	Server::Notification::Support::Batch,
	dev_log,
};

pub mod Channel;

pub mod State;

/// The window one registration may wait for company.
const Window:Duration = Duration::from_millis(16);

/// Returns the process-wide registration queue, starting the coalescer on
/// first call.
fn GetOrInitChannel() -> &'static Channel::Struct {

	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = channel::<Channel::Item>(
			crate::Server::Notification::Support::Queue::Capacity,
		);

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxBytes:1 << 20,

				MaxDelay:Window,

				MaxItems:4096,
			};

			let mut Groups:Vec<(usize, Arc<dyn RendererEmitter>, Vec<Value>)> =
				Vec::new();

			loop {
				let Collected =
					Batch::Collect(&mut Rx, &Policy, |Item:&Channel::Item| {
						match Item {
							Channel::Item::Registration {
								Descriptor, ..
							} => Batch::Estimate(Descriptor),

							Channel::Item::Barrier => 0,
						}
					})
					.await;

				let Some((Collected, _Reason)) = Collected else {
					break;
				};

				for Item in Collected {
					match Item {
						Channel::Item::Barrier => {
							// Everything before the barrier is emitted first.
							FlushGroups(&mut Groups);
						},

						Channel::Item::Registration { Emitter, Descriptor } => {
							let Owner = Batch::OwnerKey(&Emitter);

							match Groups
								.iter_mut()
								.find(|(Key, ..)| *Key == Owner)

							{
								Some((_, _, Descriptors)) => {
									Descriptors.push(Descriptor);
								},

								None => {
									Groups.push((
										Owner,

										Emitter,

										vec![Descriptor],
									))
								},
							}
						},
					}
				}

				FlushGroups(&mut Groups);
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Emits and drains every owner's queued descriptors as one
/// `sky://command/register` batch per owner.
fn FlushGroups(Groups:&mut Vec<(usize, Arc<dyn RendererEmitter>, Vec<Value>)>) {

	for (_, Emitter, Descriptors) in Groups.drain(..) {
		let Count = Descriptors.len();

		Emitter
			.Emit("sky://command/register", json!({ "commands": Descriptors }));

		dev_log!("commands", "[RegisterCommand] batch={}", Count);
	}
}

/// Flush everything queued before this point.
///
/// `UnregisterCommand` calls this so a queued registration cannot be emitted
/// after its unregister event.
pub(crate) fn FlushBarrier() {

	let Ch = GetOrInitChannel();

	if Ch.Sender.try_send(Channel::Item::Barrier).is_err() {
		dev_log!(
			"commands",

			"warn: [RegisterCommand] barrier dropped: queue full or closed"
		);
	}
}

/// Handles `registerCommand`: register synchronously, then queue for the
/// batched Sky emit.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let CommandID = V!(Parameter |> Key("commandId") |> Texted |> Or(""));

	dev_log!("command-register", "[RegisterCommand] id={}", CommandID);

	if CommandID.is_empty() {
		return;
	}

	let Kind = V!(Parameter |> Key("kind") |> Texted |> Or("command") |> Genic);

	// Synchronous registry insert so executeCommand works immediately.
	Host.RegisterCommandInRegistry(CommandID, "cocoon-main");

	// Queue for batched Sky emit.
	let Ch = GetOrInitChannel();

	let Emitter = Host.RendererEmitter();

	let Descriptor =
		json!({ "commandId": CommandID, "id": CommandID, "kind": Kind });

	if Ch
		.Sender
		.try_send(Channel::Item::Registration {
			Descriptor:Descriptor.clone(),

			Emitter:Emitter.clone(),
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
