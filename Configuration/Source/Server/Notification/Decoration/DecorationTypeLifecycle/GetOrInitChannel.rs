//! # Vine::Server::Notification::UI::Decoration::DecorationTypeLifecycle::GetOrInitChannel: the queue
//!
//! ## Contract
//!
//! - `Fn() -> &'static Channel::DecorationTypeLifecycleChannelRow`: initialises
//!   (once per process) and returns the decoration queue, starting the flusher
//!   on first call; the spawned task collects batches with `MaxBytes = 4 MiB`,
//!   `MaxDelay = Window::Const`, `MaxItems = 4096`.
//! - `MUST` group queued items by `(owner, channel)` in first-seen order and
//!   emit one `sky://decoration/<suffix>` event per group; `MUST NOT` merge two
//!   emitters.
//!
//! ## Limits
//!
//! - One process-wide flusher; a closed channel ends the task.

/// Returns the process-wide decoration queue, starting the flusher on first
/// call.
pub(super) fn Fn() -> &'static Channel::DecorationTypeLifecycleChannelRow {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = tokio::sync::mpsc::channel::<
			Item::DecorationTypeLifecycleItemRow,
		>(Queue::Const);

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
						|Item: &Item::DecorationTypeLifecycleItemRow| {
							Batch::Estimate::Fn(&Item.Payload)
						},
					)
					.await
					else {
						break;
					};

					// Group key: owner identity plus channel name. The Vec
					// keeps first-seen order, which a BBTreeMap would not.
					let mut Groups: Vec<(
						(usize, String),
						Arc<dyn RendererEmitter>,
						Vec<Value>,
					)> = Vec::new();

					for Item in Collected {
						let Key =
							(Batch::OwnerKey::Fn(&Item.Emitter), Item.Channel);

						match Groups
							.iter_mut()
							.find(|(Existing, ..)| *Existing == Key)
						{
							Some((_, _, Payloads)) => {
								Payloads.push(Item.Payload)
							},

							None => {
								Groups.push((
									Key,
									Item.Emitter,
									vec![Item.Payload],
								))
							},
						}
					}

					for ((_, ChannelName), Emitter, Payloads) in
						Groups.drain(..)
					{
						let Count = Payloads.len();

						Emitter
							.Emit(&ChannelName, json!({ "batch": Payloads }));

						dev_log!(
							"sky-emit",
							"[SkyEmit] ok channel={} batch={}",
							ChannelName,
							Count
						);
					}
				}
			},
		)
		.expect("Vine task requires a Tokio runtime");

		Channel::DecorationTypeLifecycleChannelRow { Sender: Tx }
	})
}

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	Server::Notification::Actions::Support::{Batch, Queue},
	dev_log,
};
use super::{Channel, Item, State, Window};
