//! # Notification::ProgressReport: `progress.report`
//!
//! ## What this is
//!
//! Extension Host `progress.report`. Items are pushed into a bounded-collection
//! channel; one long-lived flusher collects for one window and emits one merged
//! `sky://notification/progress-update` per `(owner, handle)`.
//!
//! ## Why it exists
//!
//! The git extension alone fires 6000+ of these per session. The per-handle
//! merge - latest non-empty `message`, summed `increment` - is what makes one
//! renderer event per handle per window possible, at zero spawns per call.
//!
//! ## What it refuses
//!
//! - One event per call: a burst collapses into a single merged update per
//!   handle.
//! - A stale message: an empty `message` never overwrites the last non-empty
//!   one.
//! - A held update: a lone report flushes at the window.
//! - A cross-owner merge: handles are keyed together with the emitter identity.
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
const WINDOW:Duration = Duration::from_millis(16);

fn GetOrInitChannel() -> &'static Channel::Struct {
	State::Const.get_or_init(|| {
		let (Tx, mut Rx) =
			tokio::sync::mpsc::unbounded_channel::<Item::Struct>();

		tokio::spawn(async move {
			let Policy = Batch::Policy {
				MaxItems:4096,

				MaxBytes:1 << 20,

				MaxDelay:WINDOW,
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
							"message": Message,
							"increment": Increment,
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
	let ProgressHandle = (Parameter)
		.get("handle")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let Message = (Parameter)
		.get("message")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let Increment = (Parameter)
		.get("increment")
		.map(|Each| Each.as_f64().unwrap_or(0.0))
		.unwrap_or(0.0);

	let Ch = GetOrInitChannel();

	let _ = Ch.Sender.send(Item::Struct {
		Emitter:Host.RendererEmitter(),

		ProgressHandle,

		Message,

		Increment,
	});
}
