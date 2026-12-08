//! # Notification::SetTextEditorDecorations: `window.setTextEditorDecorations`
//!
//! ## What this is
//!
//! Extension Host -> `window.setTextEditorDecorations`, batched by draining the
//! channel: ~5-200 calls per extension per second during scroll, emitted as one
//! renderer event per frame (a 16 ms window, then drain the stragglers).
//!
//! ## Why it exists
//!
//! The renderer emitter is captured once, as an `Arc<dyn RendererEmitter>` from
//! `VineHost::RendererEmitter()`, so the drain task never holds a reference to
//! the full host across await points.
//!
//! ## What it refuses
//!
//! - One event per call: the frame window coalesces a scroll burst into one
//!   `sky://decoration/set-ranges` emission.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::mpsc::unbounded_channel;

use crate::{
	Host::{RendererEmitter, VineHost},
	dev_log,
};

pub mod Channel;

pub mod State;

fn GetOrInitChannel(
	Emitter:Arc<dyn RendererEmitter>,
) -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = unbounded_channel::<Value>();

		tokio::spawn(async move {
			let mut Buffer:Vec<Value> = Vec::with_capacity(64);

			loop {
				match Rx.recv().await {
					None => break,
					Some(V) => Buffer.push(V),
				}

				// Drain everything already queued without blocking.
				Rx.recv_many(&mut Buffer, 4096).await;

				// One animation frame - let stragglers accumulate.
				tokio::time::sleep(std::time::Duration::from_millis(16)).await;

				// Drain again after the frame window.
				Rx.recv_many(&mut Buffer, 4096).await;

				if Buffer.is_empty() {
					continue;
				}

				let Count = Buffer.len();

				let Batch:Vec<Value> = Buffer.drain(..).collect();

				Emitter.Emit(
					"sky://decoration/set-ranges",
					json!({ "batch": Batch }),
				);

				dev_log!("sky-emit", "[DecoSet] emitted batch={}", Count);
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles `window.setTextEditorDecorations`: hand the payload to the drain
/// task.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Ch = GetOrInitChannel(Host.RendererEmitter());

	let _ = Ch.Sender.send(Parameter.clone());
}
