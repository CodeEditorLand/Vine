//! # Notification::RegisterCommand: `registerCommand`
//!
//! ## What this is
//!
//! Extension Host -> `registerCommand`, with two side effects per call: a
//! `Proxied` handler inserted into the embedder's dispatch registry through
//! `VineHost::RegisterCommandInRegistry`, and the descriptor pushed into a
//! channel-drain coalescer that emits one `sky://command/register` batch per
//! 16 ms frame.
//!
//! ## Why it exists
//!
//! The synchronous insert is what lets `commands.executeCommand` route back to
//! the Extension Host immediately; the coalescer is what keeps 1000+ individual
//! renderer events from firing during extension boot. The coalescer holds a
//! captured `Arc<dyn RendererEmitter>` so the drain task never borrows the full
//! host across await points.
//!
//! ## What it refuses
//!
//! - A nameless command: an empty `commandId` is logged and dropped before
//!   anything is registered.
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
			let mut Buffer:Vec<Value> = Vec::with_capacity(128);

			loop {
				// Block until at least one item arrives.
				match Rx.recv().await {
					None => break,
					Some(V) => Buffer.push(V),
				}

				// Drain everything already queued without blocking.
				Rx.recv_many(&mut Buffer, 4096).await;

				// One frame - let stragglers accumulate.
				tokio::time::sleep(std::time::Duration::from_millis(16)).await;

				// Drain again after the frame window.
				Rx.recv_many(&mut Buffer, 4096).await;

				if Buffer.is_empty() {
					continue;
				}

				let Count = Buffer.len();

				let Commands:Vec<Value> = Buffer.drain(..).collect();

				Emitter.Emit(
					"sky://command/register",
					json!({ "commands": Commands }),
				);

				dev_log!("commands", "[RegisterCommand] batch={}", Count);
			}
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles `registerCommand`: register synchronously, then queue for the
/// batched Sky emit.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let CommandID =
		Parameter.get("commandId").and_then(Value::as_str).unwrap_or("");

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
	let Ch = GetOrInitChannel(Host.RendererEmitter());

	let _ = Ch
		.Sender
		.send(json!({ "id": CommandID, "commandId": CommandID, "kind": Kind }));
}
