//! # Vine::Server::Notification::DecorationTypeLifecycle: decoration type create and dispose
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
//!   group per `Window` (16 ms) or batch ceiling (`4 MiB` / `4096` items).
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

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};

use crate::{
	Host::{RendererEmitter, VineHost},
	Server::Notification::Support::Batch,
	dev_log,
};

pub mod Channel;

pub mod Item;

pub mod State;

/// The window one call may wait for company.
const Window:Duration = Duration::from_millis(16);

/// Returns the process-wide decoration queue, starting the flusher on first
/// call.
fn GetOrInitChannel() -> &'static Channel::Struct {

	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = tokio::sync::mpsc::channel::<Item::Struct>(
			crate::Server::Notification::Support::Queue::Capacity,
		);

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxBytes:4 << 20,

				MaxDelay:Window,

				MaxItems:4096,
			};

			loop {
				let Collected =
					Batch::Collect(&mut Rx, &Policy, |Item:&Item::Struct| {
						Batch::Estimate(&Item.Payload)
					})
					.await;

				let Some((Collected, _Reason)) = Collected else {
					break;
				};

				// Group key: owner identity plus channel name. The Vec keeps
				// first-seen order, which a HashMap would not.
				let mut Groups:Vec<(
					(usize, String),

					Arc<dyn RendererEmitter>,

					Vec<Value>,
				)> = Vec::new();

				for Item in Collected {
					let Key = (Batch::OwnerKey(&Item.Emitter), Item.Channel);

					match Groups
						.iter_mut()
						.find(|(Existing, ..)| *Existing == Key)

					{
						Some((_, _, Payloads)) => Payloads.push(Item.Payload),

						None => {
							Groups.push((Key, Item.Emitter, vec![Item.Payload]))
						},
					}
				}

				for ((_, ChannelName), Emitter, Payloads) in Groups.drain(..) {
					let Count = Payloads.len();

					Emitter.Emit(&ChannelName, json!({ "batch": Payloads }));

					dev_log!(
						"sky-emit",

						"[SkyEmit] ok channel={} batch={}",

						ChannelName,

						Count
					);
				}
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles the decoration-type notifications: enqueue one item per call.
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) {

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

	let Ch = GetOrInitChannel();

	let Emitter = Host.RendererEmitter();

	if Ch
		.Sender
		.try_send(Item::Struct {
			Channel:EventName.clone(),

			Emitter:Emitter.clone(),

			Payload:Parameter.clone(),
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
