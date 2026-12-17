//! # Notification::SetTextEditorDecorations: `window.setTextEditorDecorations`
//!
//! ## What this is
//!
//! Extension Host -> `window.setTextEditorDecorations`, batched by collecting
//! for one window: ~5-200 calls per extension per second during scroll become
//! one renderer event per owner per window.
//!
//! ## Why it exists
//!
//! The renderer emitter is captured per item as an `Arc<dyn RendererEmitter>`,
//! so the drain task never holds a reference to the full host across await
//! points, and two hosts cannot have their batches merged.
//!
//! ## What it refuses
//!
//! - One event per call: the window coalesces a scroll burst into one
//!   `sky://decoration/set-ranges` emission per owner.
//! - A held batch: a lone call flushes at the window, not at the next call.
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

/// The window one call may wait for company.
const WINDOW:Duration = Duration::from_millis(16);

fn GetOrInitChannel() -> &'static Channel::Struct {

	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			unbounded_channel::<(Arc<dyn RendererEmitter>, Value)>();

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxItems:4096,

				MaxBytes:4 << 20,

				MaxDelay:WINDOW,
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
/// task.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Ch = GetOrInitChannel();

	let _ = Ch.Sender.send((Host.RendererEmitter(), Parameter.clone()));
}
