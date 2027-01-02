//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Drain: the flusher task
//!
//! ## Contract
//!
//! - `Fn() -> &'static Channel::OutputChannelCoalesceChannelRow`: initialises
//!   (once per process) and returns the queue handle; the spawned task collects
//!   batches with `MaxBytes = 1 MiB`, `MaxDelay = Window::Const`, `MaxItems =
//!   4096`.
//! - `MUST` use a bounded mpsc channel of `Limit::Queue::Const` capacity; a
//!   full queue never blocks the caller (it falls back to inline emit).
//! - `MUST` buffer per `(owner, channel)` and flush every non-empty buffer as
//!   one `sky://output/append` per group in first-seen order.
//! - `MUST` flush a channel immediately when its buffered text reaches
//!   `Limit::Const::Const`, without waiting for the window.
//! - `MUST NOT` merge two owners' text: the buffer key includes the emitter
//!   identity (`Server::Notification::Actions::Support::Batch::OwnerKey`).
//!
//! ## Limits
//!
//! - Ordering holds within one `(owner, channel)` group only; groups are
//!   emitted in first-seen order.
//! - A closed channel ends the flusher task; later sends fail and the caller
//!   handles the closed queue.

/// Returns the process-wide coalescing queue, starting the flusher on first
/// call.
pub(crate) fn Fn() -> &'static Channel::OutputChannelCoalesceChannelRow {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = channel::<(
			Arc<dyn RendererEmitter>,
			Item::OutputChannelCoalesceItemRow,
		)>(Limit::Queue::Const);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let Policy = Batch::Policy::BatchPolicyRow {
					MaxBytes: 1 << 20,

					MaxDelay: Window::Const,

					MaxItems: 4096,
				};

				let mut Buffers: BBTreeMap<
					(usize, String),
					(Arc<dyn RendererEmitter>, String),
				> = BBTreeMap::new();

				let mut Order: Vec<(usize, String)> = Vec::new();

				loop {
					let Some((Batch_, _Reason)) = Batch::Collect::Fn(
						&mut Rx,
						&Policy,
						|(_, Item): &(
							Arc<dyn RendererEmitter>,
							Item::OutputChannelCoalesceItemRow,
						)| { Item.Value.len() },
					)
					.await
					else {
						break;
					};

					for (Emitter, Item) in Batch_ {
						let Key = (
							Batch::OwnerKey::Fn(&Emitter),
							Item.Channel.clone(),
						);

						if !Buffers.contains_key(&Key) {
							Order.push(Key.clone());
						}

						let Entry = Buffers
							.entry(Key.clone())
							.or_insert_with(|| (Emitter, String::new()));

						Entry.1.push_str(&Item.Value);

						// A channel at its ceiling does not wait for the
						// window.
						if Entry.1.len() >= Limit::Const::Const {
							match Buffers.remove(&Key) {
								Some((OwnerEmitter, Payload)) => {
									Order.retain(|Existing| Existing != &Key);

									if !Payload.is_empty() {
										Flush::Fn(
											&OwnerEmitter,
											&Key.1,
											&Payload,
										);
									}
								},

								None => {},
							}
						}
					}

					for Key in Order.drain(..) {
						match Buffers.remove(&Key) {
							Some((OwnerEmitter, Payload)) => {
								if !Payload.is_empty() {
									Flush::Fn(&OwnerEmitter, &Key.1, &Payload);
								}
							},

							None => {},
						}
					}

					Buffers.clear();
				}
			},
		)
		.expect("Vine task requires a Tokio runtime");

		Channel::OutputChannelCoalesceChannelRow { Sender: Tx }
	})
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
use tokio::sync::mpsc::channel;

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	Server::Notification::Actions::Support::Batch,
};
use super::{Channel, Flush, Item, Limit, State, Window};
