//! # Vine::Server::Notification::UI::Progress::ProgressReport::GetOrInitChannel: the queue
//!
//! ## Contract
//!
//! - `Fn() -> &'static Channel::ProgressReportChannelRow`: initialises (once
//!   per process) and returns the progress queue, starting the flusher on first
//!   call; the spawned task collects batches with `MaxBytes = 1 MiB`, `MaxDelay
//!   = Window::Const`, `MaxItems = 4096`.
//! - `MUST` merge queued items per `(owner, handle)` into one
//!   `sky://notification/progress-update`; `MUST NOT` merge two emitters.
//!
//! ## Limits
//!
//! - One process-wide flusher; a closed channel ends the task.

/// Returns the process-wide progress queue, starting the flusher on first
/// call.
pub(super) fn Fn() -> &'static Channel::ProgressReportChannelRow {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = tokio::sync::mpsc::channel::<
			Item::ProgressReportItemRow,
		>(Queue::Const);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let Policy = Batch::Policy::BatchPolicyRow {
					MaxBytes: 1 << 20,

					MaxDelay: Window::Const,

					MaxItems: 4096,
				};

				loop {
					let Some((Collected, _Reason)) = Batch::Collect::Fn(
						&mut Rx,
						&Policy,
						|Item: &Item::ProgressReportItemRow| {
							Item.Message.len() + Item.ProgressHandle.len() + 32
						},
					)
					.await
					else {
						break;
					};

					let mut Groups: Vec<(
						(usize, String),
						Arc<dyn RendererEmitter>,
						String,
						f64,
					)> = Vec::new();

					for Item in Collected {
						let Key = (
							Batch::OwnerKey::Fn(&Item.Emitter),
							Item.ProgressHandle,
						);

						match Groups
							.iter_mut()
							.find(|(Existing, ..)| *Existing == Key)
						{
							Some((_, _, Message, Increment)) => {
								if !Item.Message.is_empty() {
									*Message = Item.Message;
								}

								*Increment += Item.Increment;
							},

							None => {
								Groups.push((
									Key,
									Item.Emitter,
									Item.Message,
									Item.Increment,
								))
							},
						}
					}

					for ((_, ProgressHandleID), Emitter, Message, Increment) in
						Groups.drain(..)
					{
						Emitter.Emit(
							"sky://notification/progress-update",
							json!({
								"id": ProgressHandleID,
								"increment": Increment,
								"message": Message,
							}),
						);

						dev_log!(
							"sky-emit",
							"[ProgressReport] emit handle={} increment={}",
							ProgressHandleID,
							Increment
						);
					}
				}
			},
		)
		.expect("Vine task requires a Tokio runtime");

		Channel::ProgressReportChannelRow { Sender: Tx }
	})
}

use std::{sync::Arc, time::Duration};

use serde_json::json;

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	Server::Notification::Actions::Support::{Batch, Queue},
	dev_log,
};
use super::{Channel, Item, State, Window};
