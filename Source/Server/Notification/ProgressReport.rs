//! # Notification::ProgressReport: `progress.report`
//!
//! ## What this is
//!
//! Extension Host `progress.report`. Items are pushed into an unbounded
//! channel; one long-lived flusher wakes on the first item, drains, sleeps one
//! frame (16 ms), drains again, then emits one merged
//! `sky://notification/progress-update` per progress handle.
//!
//! ## Why it exists
//!
//! The git extension alone fires 6000+ of these per session. The per-handle
//! merge
//! - latest non-empty `message`, summed `increment` - is what makes one
//!   renderer
//! event per handle per frame possible, at zero spawns per call.
//!
//! ## What it refuses
//!
//! - One event per call: a burst collapses into a single merged update per
//!   handle.
//! - A stale message: an empty `message` never overwrites the last non-empty
//!   one.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

pub mod Channel;

pub mod Item;

pub mod State;

fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			tokio::sync::mpsc::unbounded_channel::<Item::Struct>();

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

				let mut ByHandle:std::collections::HashMap<
					String,
					(
						std::sync::Arc<dyn crate::Host::RendererEmitter>,
						String,
						f64,
					),
				> = std::collections::HashMap::new();

				for Item in Buffer.drain(..) {
					let Entry = ByHandle
						.entry(Item.ProgressHandle.clone())
						.or_insert_with(|| {
							(Item.Emitter.clone(), String::new(), 0.0)
						});

					if !Item.Message.is_empty() {
						Entry.1 = Item.Message;
					}

					Entry.2 += Item.Increment;
				}

				for (ProgressHandleID, (Emitter, Message, Increment)) in
					ByHandle
				{
					Emitter.Emit(
						"sky://notification/progress-update",
						json!({
							"id": ProgressHandleID,
							"message": Message,
							"increment": Increment,
						}),
					);

					dev_log!(
						"sky-emit",
						"[ProgressReport] emit handle={} increment={}",
						ProgressHandleID,
						Increment
					);
				}
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles `progress.report`: enqueue one item per call.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let ProgressHandle = Parameter
		.get("handle")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Message = Parameter
		.get("message")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Increment =
		Parameter.get("increment").and_then(Value::as_f64).unwrap_or(0.0);

	let Ch = GetOrInitChannel();

	let _ = Ch.Sender.send(Item::Struct {
		Emitter:Host.RendererEmitter(),
		ProgressHandle,
		Message,
		Increment,
	});
}
