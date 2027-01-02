//! # Vine::Server::Notification::Actions::Command::RegisterCommand::GetOrInitChannel: the queue
//!
//! ## Contract
//!
//! - `Fn() -> &'static Channel::RegisterCommandChannelRow`: initialises (once
//!   per process) and returns the registration queue, starting the coalescer on
//!   first call; the spawned task collects batches with `MaxBytes = 1 MiB`,
//!   `MaxDelay = Window::Const`, `MaxItems = 4096`.
//! - `MUST` emit queued descriptors as one `sky://command/register` per owner,
//!   flushing everything before a `Barrier` item first.
//!
//! ## Limits
//!
//! - One process-wide coalescer; a closed channel ends the task.

/// Returns the process-wide registration queue, starting the coalescer on
/// first call.
pub(super) fn Fn() -> &'static Channel::RegisterCommandChannelRow {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			channel::<Channel::Item::ChannelItemEnum>(Queue::Const);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let Policy = Batch::Policy::BatchPolicyRow {
					MaxBytes: 1 << 20,

					MaxDelay: Window::Const,

					MaxItems: 4096,
				};

				let mut Groups: Vec<(
					usize,
					Arc<dyn RendererEmitter>,
					Vec<Value>,
				)> = Vec::new();

				loop {
					let Some((Collected, _Reason)) = Batch::Collect::Fn(
						&mut Rx,
						&Policy,
						|Item: &Channel::Item::ChannelItemEnum| {
							match Item {
								Channel::Item::ChannelItemEnum::Registration {
									Descriptor,
									..
								} => Batch::Estimate::Fn(Descriptor),

								Channel::Item::ChannelItemEnum::Barrier => 0,
							}
						},
					)
					.await
					else {
						break;
					};

					for Item in Collected {
						match Item {
							Channel::Item::ChannelItemEnum::Barrier => {
								// Everything before the barrier is emitted
								// first.
								FlushGroups::Fn(&mut Groups);
							},

							Channel::Item::ChannelItemEnum::Registration {
								Emitter,
								Descriptor,
							} => {
								let Owner = Batch::OwnerKey::Fn(&Emitter);

								match Groups
									.iter_mut()
									.find(|(Key, ..)| *Key == Owner)
								{
									Some((_, _, Descriptors)) => {
										Descriptors.push(Descriptor);
									},

									None => {
										Groups.push((
											Owner,
											Emitter,
											vec![Descriptor],
										))
									},
								}
							},
						}
					}

					FlushGroups::Fn(&mut Groups);
				}
			},
		)
		.expect("Vine task requires a Tokio runtime");

		Channel::RegisterCommandChannelRow { Sender: Tx }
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
use super::{Channel, FlushGroups, State, Window};
