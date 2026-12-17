//! # OutputChannelCoalesce::Drain: the flusher task
//!
//! ## What this is
//!
//! Collects appends for one window (or until a channel reaches its byte
//! ceiling), then flushes every non-empty buffer as one `sky://output/append`
//! per owner and channel.
//!
//! ## Why it exists
//!
//! The old loop called `recv_many` twice around the sleep. Tokio's `recv_many`
//! waits when the queue is empty, so a lone append was held until a second
//! append arrived instead of flushing at the window. Buffers were also keyed by
//! channel name alone, so two hosts using the same channel name shared one
//! buffer and the second host's text was emitted through the first host's
//! emitter.
//!
//! ## What it refuses
//!
//! - A cross-owner merge: the buffer key is `(owner, channel)`.
//! - An unbounded buffer: a channel that reaches `Limit::Const` is flushed at
//!   once, and the batch itself has item and byte ceilings.

use std::{collections::HashMap, sync::Arc};

use tokio::sync::mpsc::unbounded_channel;

use crate::Host::RendererEmitter;

use super::{
	super::Support::Batch,
	Channel,
	Flush,
	Item,
	Limit,
	State,
	Window,
};

pub(crate) fn Fn() -> &'static Channel::Struct {

	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			unbounded_channel::<(Arc<dyn RendererEmitter>, Item::Struct)>();

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxItems:4096,

				MaxBytes:1 << 20,

				MaxDelay:Window::Const,
			};

			let mut Buffers:HashMap<
				(usize, String),
				(Arc<dyn RendererEmitter>, String),
			> = HashMap::new();

			let mut Order:Vec<(usize, String)> = Vec::new();

			loop {
				let Collected = Batch::Collect(
					&mut Rx,

					&Policy,

					|(_, Item):&(Arc<dyn RendererEmitter>, Item::Struct)| {
						Item.Value.len()
					},
				)
				.await;

				let Some((Batch_, _Reason)) = Collected else {
					break;
				};

				for (Emitter, Item) in Batch_ {
					let Key = (Batch::OwnerKey(&Emitter), Item.Channel.clone());

					if !Buffers.contains_key(&Key) {
						Order.push(Key.clone());
					}

					let Entry = Buffers
						.entry(Key.clone())
						.or_insert_with(|| (Emitter, String::new()));

					Entry.1.push_str(&Item.Value);

					// A channel at its ceiling does not wait for the window.
					if Entry.1.len() >= Limit::Const {
						match Buffers.remove(&Key) {
							Some((OwnerEmitter, Payload)) => {
								Order.retain(|Existing| Existing != &Key);

								if !Payload.is_empty() {
									Flush::Fn(&OwnerEmitter, &Key.1, &Payload);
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
		});

		Channel::Struct { Sender:Tx }
	})
}
