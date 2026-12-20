//! # Vine::Server::Notification::ProgressReport: `progress.report`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `handle` and `message` (default `""`) and
//!   `increment` (number, default `0.0`) and enqueues one item with the host's
//!   renderer emitter.
//! - `MUST` merge queued items per `(owner, handle)` into one
//!   `sky://notification/progress-update` with `{ "id", "increment", "message"
//!   }` per `Window` (16 ms) or batch ceiling (`1 MiB` / `4096` items).
//! - `MUST` keep the latest non-empty `message`: an empty one never overwrites
//!   a non-empty one, and `increment` values are summed.
//! - `MUST NOT` merge two emitters' updates: the group key includes the emitter
//!   identity (`Batch::OwnerKey`).
//!
//! ## Limits
//!
//! - A full or closed queue emits the single update inline instead of queueing
//!   it; no update is dropped.
//! - `increment` is read with `as_f64()`; a non-numeric value becomes `0.0`.
//!
//! Because: the git extension alone fires thousands of these per session; one
//! merged update per handle per window keeps that to one renderer event per
//! handle and no spawn per call.
//!
//! Implementation detail: `GetOrInitChannel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};

use crate::{
	Host::{RendererEmitter, VineHost},
	Server::Notification::Support::Batch,
	dev_log,
};

pub mod Channel;

pub mod Item;

pub mod State;

/// The window one report may wait for company.
const Window:Duration = Duration::from_millis(16);

/// Returns the process-wide progress queue, starting the flusher on first
/// call.
fn GetOrInitChannel() -> &'static Channel::Struct {

	State::Const.get_or_init(|| {
		let (Tx, mut Rx) = tokio::sync::mpsc::channel::<Item::Struct>(
			crate::Server::Notification::Support::Queue::Capacity,
		);

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxBytes:1 << 20,

				MaxDelay:Window,

				MaxItems:4096,
			};

			loop {
				let Collected =
					Batch::Collect(&mut Rx, &Policy, |Item:&Item::Struct| {
						Item.Message.len() + Item.ProgressHandle.len() + 32
					})
					.await;

				let Some((Collected, _Reason)) = Collected else {
					break;
				};

				let mut Groups:Vec<(
					(usize, String),

					Arc<dyn RendererEmitter>,

					String,

					f64,
				)> = Vec::new();

				for Item in Collected {
					let Key =
						(Batch::OwnerKey(&Item.Emitter), Item.ProgressHandle);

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
		});

		Channel::Struct { Sender:Tx }
	})
}

/// Handles `progress.report`: enqueue one item per call.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let ProgressHandle =
		V!(Parameter |> Key("handle") |> Texted |> Or("") |> Genic);

	let Message = V!(Parameter |> Key("message") |> Texted |> Or("") |> Genic);

	let Increment = V!(Parameter
		|> Key("increment")
		|> Map(|Each| Each.as_f64().unwrap_or(0.0))
		|> Or(0.0));

	let Ch = GetOrInitChannel();

	let Emitter = Host.RendererEmitter();

	let Item = Item::Struct {
		Emitter:Emitter.clone(),

		Increment,

		Message:Message.clone(),

		ProgressHandle:ProgressHandle.clone(),
	};

	if Ch.Sender.try_send(Item).is_err() {
		// Bounded queue full or flusher gone: emit this update inline so the
		// progress bar still moves.
		Emitter.Emit(
			"sky://notification/progress-update",

			json!({
				"id": ProgressHandle,
				"increment": Increment,
				"message": Message,
			}),
		);

		dev_log!(
			"sky-emit",

			"warn: [ProgressReport] queue full/closed; emitted inline handle={}",

			ProgressHandle
		);
	}
}
