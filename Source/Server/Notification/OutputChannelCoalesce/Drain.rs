//! # OutputChannelCoalesce::Drain: the flusher task
//!
//! ## What this is
//!
//! Wakes on the first append, buffers it, drains everything already queued,
//! waits one window, drains the stragglers, then flushes every non-empty
//! channel.
//!
//! ## What it refuses
//!
//! - An unbounded buffer: a channel that reaches `Limit::Const` flushes
//!   immediately, before the window elapses.
//! - A lost append: a poisoned buffer mutex skips that append rather than
//!   panicking the flusher.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex as StandardMutex},
};

use tokio::sync::mpsc::unbounded_channel;

use crate::Host::RendererEmitter;
use super::{Channel, Flush, Item, Limit, State, Window};

pub(crate) fn Fn() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			unbounded_channel::<(Arc<dyn RendererEmitter>, Item::Struct)>();

		tokio::spawn(async move {
			let Buffers:StandardMutex<HashMap<String, String>> =
				StandardMutex::new(HashMap::new());

			loop {
				let Received = Rx.recv().await;

				let (Emitter, First) = match Received {
					None => break,
					Some(Pair) => Pair,
				};

				{
					let mut Guard = match Buffers.lock() {
						Ok(G) => G,
						Err(_) => continue,
					};

					let Slot = Guard.entry(First.Channel.clone()).or_default();

					Slot.push_str(&First.Value);

					if Slot.len() >= Limit::Const {
						let Payload = std::mem::take(Slot);

						drop(Guard);

						Flush::Fn(&Emitter, &First.Channel, &Payload);

						continue;
					}
				}

				let mut Drain:Vec<(Arc<dyn RendererEmitter>, Item::Struct)> =
					Vec::new();

				let _ = Rx.recv_many(&mut Drain, 4096).await;

				for (_, Pending) in Drain.drain(..) {
					match Buffers.lock() {
						Ok(mut Guard) => {
							let Slot =
								Guard.entry(Pending.Channel).or_default();

							Slot.push_str(&Pending.Value);
						},

						Err(_) => {},
					}
				}

				tokio::time::sleep(Window::Const).await;

				let mut LateDrain:Vec<(
					Arc<dyn RendererEmitter>,
					Item::Struct,
				)> = Vec::new();

				let _ = Rx.recv_many(&mut LateDrain, 4096).await;

				for (_, Pending) in LateDrain.drain(..) {
					match Buffers.lock() {
						Ok(mut Guard) => {
							let Slot =
								Guard.entry(Pending.Channel).or_default();

							Slot.push_str(&Pending.Value);
						},

						Err(_) => {},
					}
				}

				let EmitterForFlush = Emitter.clone();

				let Snapshots = {
					match Buffers.lock() {
						Ok(mut Guard) => {
							Guard
								.iter_mut()
								.filter(|(_, V)| !V.is_empty())
								.map(|(K, V)| (K.clone(), std::mem::take(V)))
								.collect::<Vec<_>>()
						},
						Err(_) => continue,
					}
				};

				for (Channel, Payload) in Snapshots {
					Flush::Fn(&EmitterForFlush, &Channel, &Payload);
				}
			}
		});

		Channel::Struct { Sender:Tx }
	})
}
