//! # Vine::Server::Notification::UI::Decoration::SetTextEditorDecorations::GetOrInitChannel: the queue
//!
//! ## Contract
//!
//! - `Fn() -> &'static Channel::SetTextEditorDecorationsChannelRow`:
//!   initialises (once per process) and returns the decoration-range queue,
//!   starting the flusher on first call; the spawned task collects batches with
//!   `MaxBytes = 4 MiB`, `MaxDelay = Window::Const`, `MaxItems = 4096`.
//! - `MUST` emit one `sky://decoration/set-ranges` batch per owner and `MUST
//!   NOT` merge two emitters.
//!
//! ## Limits
//!
//! - One process-wide flusher; a closed channel ends the task.

/// Returns the process-wide decoration-range queue, starting the flusher on
/// first call.
pub(super) fn Fn() -> &'static Channel::SetTextEditorDecorationsChannelRow {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			channel::<(Arc<dyn RendererEmitter>, Value)>(Queue::Const);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let Policy = Batch::Policy::BatchPolicyRow {
					MaxBytes: 4 << 20,

					MaxDelay: Window::Const,

					MaxItems: 4096,
				};

				loop {
					let Some((Collected, _Reason)) = Batch::Collect::Fn(
						&mut Rx,
						&Policy,
						|(_, Value): &(Arc<dyn RendererEmitter>, Value)| {
							Batch::Estimate::Fn(Value)
						},
					)
					.await
					else {
						break;
					};

					let mut Groups: Vec<(
						usize,
						Arc<dyn RendererEmitter>,
						Vec<Value>,
					)> = Vec::new();

					for (Emitter, Value) in Collected {
						let Owner = Batch::OwnerKey::Fn(&Emitter);

						match Groups.iter_mut().find(|(Key, ..)| *Key == Owner)
						{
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

						dev_log!(
							"sky-emit",
							"[DecoSet] emitted batch={}",
							Count
						);
					}
				}
			},
		)
		.expect("Vine task requires a Tokio runtime");

		Channel::SetTextEditorDecorationsChannelRow { Sender: Tx }
	})
}

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};
use tokio::sync::mpsc::channel;

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	Server::Notification::Actions::Support::{Batch, Queue},
	dev_log,
};
use super::{Channel, State, Window};
