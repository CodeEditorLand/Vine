//! # Vine::Server::Notification::OutputChannelCoalesce: per-channel append
//! buffer
//!
//! ## Contract
//!
//! - `Submit(<Emitter>, <Channel>, <Value>) -> Outcome`: refuses when
//!   `Disabled::Fn()` is true (`Outcome::Disabled`), otherwise `try_send`s the
//!   `(Emitter, Item::Struct)` pair into the bounded queue (`Limit::Queue`
//!   capacity) and reports `Outcome::Queued`, `Outcome::Full` when the queue is
//!   full, or `Outcome::Closed` when the flusher is gone.
//! - `Fn(<Emitter>, <Channel>, <Value>) -> bool`: `true` only when `Submit`
//!   returned `Outcome::Queued`.
//! - `MUST` buffer per `(owner, channel)` and flush the concatenated text as
//!   one `sky://output/append` emit plus one dev-log line per group, preserving
//!   first-seen order.
//! - `MUST` flush a channel at `Limit::Const` without waiting for the window.
//!
//! ## Limits
//!
//! - Flush latency is bounded by `Window::Const` (50 ms) and the per-channel
//!   byte ceiling, not by a hard real-time guarantee.
//! - Ordering holds within one process and one `(owner, channel)` group only.
//! - `OutputCoalesce=0` reverts to per-append emit in the caller
//!   (`OutputChannelAppend`).

use std::{
	collections::HashMap,
	sync::{Arc, Mutex as StandardMutex, OnceLock},
	time::Duration,
};

use serde_json::{Value, json};
use tokio::sync::mpsc::{Sender, error::TrySendError};

use crate::{Host::RendererEmitter, dev_log};

pub mod Channel;

pub mod Disabled;

pub mod Drain;

pub mod Flush;

pub mod Item;

pub mod Limit;

pub mod State;

pub mod Window;

/// What happened to a submitted append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
	/// The coalescer owns the item and will flush it within `Window::Const`.
	Queued,

	/// Coalescing is disabled: the caller must flush inline.
	Disabled,

	/// The bounded queue is full: the caller must flush inline.
	Full,

	/// The flusher is gone: the caller must flush inline or drop explicitly.
	Closed,
}

/// Try to enqueue one append on `Sender` without blocking.
pub(crate) fn Send_To(
	Sender:&Sender<(Arc<dyn RendererEmitter>, Item::Struct)>,

	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> Outcome {
	match Sender.try_send((Emitter, Item::Struct { Channel, Value })) {
		Ok(()) => Outcome::Queued,

		Err(TrySendError::Full(_)) => Outcome::Full,

		Err(TrySendError::Closed(_)) => Outcome::Closed,
	}
}

/// Submit a pending append for coalescing.
pub fn Submit(
	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> Outcome {
	if Disabled::Fn() {
		return Outcome::Disabled;
	}

	let Ch = Drain::Fn();

	Send_To(&Ch.Sender, Emitter, Channel, Value)
}

/// Submit a pending append for coalescing. Returns `true` when the item was
/// enqueued (the coalescer flushes within `Window::Const`), `false` when the
/// caller must flush inline - coalescing is disabled or the flusher is gone.
pub fn Fn(
	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> bool {
	Submit(Emitter, Channel, Value) == Outcome::Queued
}

#[cfg(test)]
mod Tests {
	use std::sync::Arc;

	use tokio::sync::mpsc::channel;

	use super::*;

	struct TestEmitter;

	impl RendererEmitter for TestEmitter {
		fn Emit(&self, _Channel:&str, _Payload:Value) {}
	}

	#[test]
	fn Send_To_Reports_Queued_Full_And_Closed() {
		let (Tx, mut Rx) = channel(1);

		let Emitter:Arc<dyn RendererEmitter> = Arc::new(TestEmitter);

		assert_eq!(
			Send_To(&Tx, Emitter.clone(), "c".to_string(), "a".to_string()),
			Outcome::Queued
		);

		// The bounded queue is full: the caller falls back to inline emit.
		assert_eq!(
			Send_To(&Tx, Emitter.clone(), "c".to_string(), "b".to_string()),
			Outcome::Full
		);

		// Draining one slot makes room again.
		assert!(Rx.try_recv().is_ok());

		assert_eq!(
			Send_To(&Tx, Emitter.clone(), "c".to_string(), "c".to_string()),
			Outcome::Queued
		);

		drop(Rx);

		assert_eq!(
			Send_To(&Tx, Emitter, "c".to_string(), "d".to_string()),
			Outcome::Closed
		);
	}

	/// Every coalescer shares the one bounded queue capacity.
	#[test]
	fn QueueCapacityIsShared() {
		assert_eq!(
			super::Limit::Queue,
			crate::Server::Notification::Support::Queue::Capacity
		);

		assert_eq!(crate::Server::Notification::Support::Queue::Capacity, 1024);
	}

	/// A burst of appends across channels coalesces into a few emits while
	/// preserving every queued byte, and the bounded queue reports `Full`
	/// instead of growing without limit.
	#[tokio::test]
	async fn Coalesces_Burst_Into_Few_Emits() {
		use std::sync::atomic::{AtomicUsize, Ordering};

		struct CountingEmitter {
			Count:AtomicUsize,

			Bytes:AtomicUsize,
		}

		impl RendererEmitter for CountingEmitter {
			fn Emit(&self, _Channel:&str, Payload:Value) {
				self.Count.fetch_add(1, Ordering::Relaxed);

				if let Some(Text) = Payload.get("value").and_then(Value::as_str)
				{
					self.Bytes.fetch_add(Text.len(), Ordering::Relaxed);
				}
			}
		}

		let Counter = Arc::new(CountingEmitter {
			Count:AtomicUsize::new(0),

			Bytes:AtomicUsize::new(0),
		});

		let Emitter:Arc<dyn RendererEmitter> = Counter.clone();

		let mut Queued = 0usize;

		let mut Queued_Bytes = 0usize;

		let mut Full = 0usize;

		for Index in 0..1000 {
			let Channel = format!("c{}", Index % 4);

			let Text = format!("line {Index}\n");

			match Submit(Emitter.clone(), Channel, Text.clone()) {
				Outcome::Queued => {
					Queued += 1;

					Queued_Bytes += Text.len();
				},

				Outcome::Full => {
					Full += 1;
				},

				Outcome::Disabled | Outcome::Closed => {},
			}
		}

		assert!(Queued > 0, "coalescer must accept appends");

		assert_eq!(
			Queued + Full,
			1000,
			"every append is either queued or reported full"
		);

		tokio::time::sleep(std::time::Duration::from_millis(200)).await;

		let Emits = Counter.Count.load(Ordering::Relaxed);

		let Bytes = Counter.Bytes.load(Ordering::Relaxed);

		assert!(Emits > 0, "queued text must be flushed");

		assert_eq!(Bytes, Queued_Bytes, "no queued byte may be dropped");

		assert!(
			Emits < Queued,
			"burst must coalesce ({Emits} emits for {Queued} appends)"
		);
	}
}
