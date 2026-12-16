//! # Notification::RegisterCommand: `registerCommand`
//!
//! ## What this is
//!
//! Extension Host -> `registerCommand`, with two side effects per call: a
//! `Proxied` handler inserted into the embedder's dispatch registry through
//! `VineHost::RegisterCommandInRegistry`, and the descriptor pushed into a
//! bounded coalescer that emits one `sky://command/register` batch per window.
//!
//! ## Why it exists
//!
//! The synchronous insert is what lets `commands.executeCommand` route back to
//! the Extension Host immediately; the coalescer is what keeps 1000+ individual
//! renderer events from firing during extension boot.
//!
//! ## What it refuses
//!
//! - A nameless command: an empty `commandId` is logged and dropped before
//!   anything is registered.
//! - A held batch: the coalescer flushes at the window even when no second
//!   registration arrives.
//! - A cross-owner merge: groups are keyed by emitter identity.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};
use tokio::sync::mpsc::unbounded_channel;

use crate::{
	Host::{RendererEmitter, VineHost},
	Server::Notification::Support::Batch,
	dev_log,
};

pub mod Channel;

pub mod State;

/// The window one registration may wait for company.
const WINDOW:Duration = Duration::from_millis(16);

fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = unbounded_channel::<Channel::Item>();

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxItems:4096,

				MaxBytes:1 << 20,

				MaxDelay:WINDOW,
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

	let _ = Ch.Sender.send(Channel::Item::Barrier);
}

/// Handles `registerCommand`: register synchronously, then queue for the
/// batched Sky emit.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let CommandID = (Parameter)
		.get("commandId")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

	dev_log!("command-register", "[RegisterCommand] id={}", CommandID);

	if CommandID.is_empty() {
		return;
	}

	let Kind = Parameter
		.get("kind")
		.and_then(Value::as_str)
		.unwrap_or("command")
		.to_string();

	// Synchronous registry insert so executeCommand works immediately.
	Host.RegisterCommandInRegistry(CommandID, "cocoon-main");

	// Queue for batched Sky emit.
	let Ch = GetOrInitChannel();

	let _ = Ch.Sender.send(Channel::Item::Registration {
		Emitter:Host.RendererEmitter(),

		Descriptor:json!({ "id": CommandID, "commandId": CommandID, "kind": Kind }),
	});
}
