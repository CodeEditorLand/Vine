//! # Notification::DecorationTypeLifecycle: decoration type create and dispose
//!
//! ## What this is
//!
//! Extension Host `window.createTextEditorDecorationType` /
//! `window.disposeTextEditorDecorationType`. The payload is forwarded on
//! `sky://decoration/<suffix>` as a batch; Sky demultiplexes back to
//! per-decoration `cel:decoration:*` CustomEvents.
//!
//! ## Why it exists
//!
//! ~337 create plus 317 dispose calls per session. One long-lived flusher
//! collects for one window and emits one batched event per `(owner, channel)` -
//! so a session costs one task, not 650 spawns.
//!
//! ## What it refuses
//!
//! - One event per call: the batch is grouped, so a boot burst becomes a
//!   handful of renderer events.
//! - A reordered group: groups are emitted in first-seen order, so a create is
//!   not overtaken by its dispose.
//! - A cross-owner merge: the group key includes the emitter identity.
//! - A short method name: the `window.` prefix is stripped explicitly and a
//!   name without it is refused instead of slicing by byte offset.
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

fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			tokio::sync::mpsc::unbounded_channel::<Item::Struct>();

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

	let _ = Ch.Sender.send(Item::Struct {
		Channel:EventName,

		Emitter:Host.RendererEmitter(),

		Payload:Parameter.clone(),
	});
}
