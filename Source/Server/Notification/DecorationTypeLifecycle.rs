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
//! ~337 create plus 317 dispose calls per session. One long-lived flusher wakes on
//! the first item, drains, sleeps one frame (16 ms), drains the stragglers, then
//! emits one batched event per channel name - so a session costs one task, not
//! 650 spawns.
//!
//! ## What it refuses
//!
//! - One event per call: the batch is grouped by channel name, so a boot burst
//!   becomes a handful of renderer events.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use serde_json::{Value, json};

use crate::{
	Host::VineHost,
	dev_log,
};

pub mod Channel;

pub mod Item;

pub mod State;

fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = tokio::sync::mpsc::unbounded_channel::<Item::Struct>();

		tokio::spawn(async move {
			let mut Buffer:Vec<Item::Struct> = Vec::with_capacity(64);

			loop {
				match Rx.recv().await {
					None => break,
					Some(Item) => Buffer.push(Item),
				}

				Rx.recv_many(&mut Buffer, 4096).await;

				tokio::time::sleep(std::time::Duration::from_millis(16)).await;

				Rx.recv_many(&mut Buffer, 4096).await;

				if Buffer.is_empty() {
					continue;
				}

				let Emitter = Buffer[0].Emitter.clone();

				let mut ByChannel:std::collections::HashMap<
					String,
					Vec<Value>,
				> = std::collections::HashMap::new();

				for Item in Buffer.drain(..) {
					ByChannel
						.entry(Item.Channel)
						.or_default()
						.push(Item.Payload);
				}

				for (ChannelName, Payloads) in ByChannel {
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
	let EventName =
		format!("sky://decoration/{}", &MethodName["window.".len()..]);

	let Ch = GetOrInitChannel();

	let _ = Ch.Sender.send(Item::Struct {
		Emitter:Host.RendererEmitter(),
		Channel:EventName,
		Payload:Parameter.clone(),
	});
}
