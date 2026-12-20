//! # Vine::Server::Notification::SetTextEditorDecorations: `window.setTextEditorDecorations`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: clones `<Parameter>` and enqueues it with the
//!   host's renderer emitter.
//! - `MUST` collect for one `Window` (16 ms) or batch ceiling (`4 MiB` / `4096`
//!   items) and emit one `sky://decoration/set-ranges` with `{ "batch": [...]
//!   }` per owner.
//! - `MUST NOT` merge two emitters' batches: groups are keyed by emitter
//!   identity (`Batch::OwnerKey`).
//!
//! ## Limits
//!
//! - A full or closed queue emits the single payload inline as a one-item
//!   batch instead of queueing it; no payload is dropped.
//! - A lone call flushes at the window, not on the next call.
//!
//! Because: the renderer emitter is captured per item as an
//! `Arc<dyn RendererEmitter>`, so the drain task never holds the host across
//! await points.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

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

/// The window one call may wait for company.
const Window:Duration = Duration::from_millis(16);

/// Returns the process-wide decoration-range queue, starting the flusher on
/// first call.
fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = channel::<(Arc<dyn RendererEmitter>, Value)>(
			crate::Server::Notification::Support::Queue::Capacity,
		);

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxBytes:4 << 20,

				MaxDelay:Window,

				MaxItems:4096,
			};

			loop {
				let Collected = Batch::Collect(
					&mut Rx,
					&Policy,
					|(_, Value):&(Arc<dyn RendererEmitter>, Value)| {
						Batch::Estimate(Value)
					},
				)
				.await;

				let Some((Collected, _Reason)) = Collected else {
					break;
				};

				let mut Groups:Vec<(
					usize,
					Arc<dyn RendererEmitter>,
					Vec<Value>,
				)> = Vec::new();

				for (Emitter, Value) in Collected {
					let Owner = Batch::OwnerKey(&Emitter);

					match Groups.iter_mut().find(|(Key, ..)| *Key == Owner) {
						Some((_, _, Values)) => Values.push(Value),

						None => Groups.push((Owner, Emitter, vec![Value])),
					}
				}

				for (_, Emitter, Values) in Groups.drain(..) {
					let Count = Values.len();

					Emitter.Emit(
						"sky://decoration/set-ranges",
						json!({ "batch": Values }),
					);

					dev_log!("sky-emit", "[DecoSet] emitted batch={}", Count);
				}
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles `window.setTextEditorDecorations`: hand the payload to the drain
/// task, or emit it inline when the bounded queue is full or closed.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Ch = GetOrInitChannel();

	let Emitter = Host.RendererEmitter();

	if Ch
		.Sender
		.try_send((Emitter.clone(), Parameter.clone()))
		.is_err()
	{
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
