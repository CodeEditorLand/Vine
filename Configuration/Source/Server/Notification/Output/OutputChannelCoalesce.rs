//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce: per-channel append
//! buffer
//!
//! ## Contract
//!
//! - `Submit::Fn(<Emitter>, <Channel>, <Value>) ->
//!   Outcome::OutputChannelCoalesceOutcomeEnum`: refuses when `Disabled::Fn()`
//!   is true (`Outcome::OutputChannelCoalesceOutcomeEnum::Disabled`), otherwise
//!   `try_send`s the `(Emitter, Item::OutputChannelCoalesceItemRow)` pair into
//!   the bounded queue (`Limit::Queue::Const` capacity) and reports
//!   `Outcome::OutputChannelCoalesceOutcomeEnum::Queued`,
//!   `Outcome::OutputChannelCoalesceOutcomeEnum::Full` when the queue is full,
//!   or `Outcome::OutputChannelCoalesceOutcomeEnum::Closed` when the flusher is
//!   gone.
//! - `Fn(<Emitter>, <Channel>, <Value>) -> bool`: `true` only when `Submit::Fn`
//!   returned `Outcome::OutputChannelCoalesceOutcomeEnum::Queued`.
//! - `MUST` buffer per `(owner, channel)` and flush the concatenated text as
//!   one `sky://output/append` emit plus one dev-log line per group, preserving
//!   first-seen order.
//! - `MUST` flush a channel at `Limit::Const::Const` without waiting for the
//!   window.
//!
//! ## Limits
//!
//! - Flush latency is bounded by `Window::Const` (50 ms) and the per-channel
//!   byte ceiling, not by a hard real-time guarantee.
//! - Ordering holds within one process and one `(owner, channel)` group only.
//! - `OutputCoalesce=0` reverts to per-append emit in the caller
//!   (`OutputChannelAppend`).

#[path = "OutputChannelCoalesce/Channel.rs"]
pub mod Channel;

#[path = "OutputChannelCoalesce/Disabled.rs"]
pub mod Disabled;

#[path = "OutputChannelCoalesce/Drain.rs"]
pub mod Drain;

#[path = "OutputChannelCoalesce/Flush.rs"]
pub mod Flush;

#[path = "OutputChannelCoalesce/Item.rs"]
pub mod Item;

#[path = "OutputChannelCoalesce/Limit.rs"]
pub mod Limit;

#[path = "OutputChannelCoalesce/Outcome.rs"]
pub mod Outcome;

#[path = "OutputChannelCoalesce/Send_To.rs"]
pub mod Send_To;

#[path = "OutputChannelCoalesce/State.rs"]
pub mod State;

#[path = "OutputChannelCoalesce/Submit.rs"]
pub mod Submit;

#[path = "OutputChannelCoalesce/Window.rs"]
pub mod Window;

/// Submit a pending append for coalescing. Returns `true` when the item was
/// enqueued (the coalescer flushes within `Window::Const`), `false` when the
/// caller must flush inline - coalescing is disabled or the flusher is gone.
pub fn Fn(
	Emitter: Arc<dyn RendererEmitter>,

	Channel: String,

	Value: String,
) -> bool {
	Submit::Fn(Emitter, Channel, Value)
		== Outcome::OutputChannelCoalesceOutcomeEnum::Queued
}

#[cfg(test)]
mod Tests {
	struct TestEmitter;

	impl RendererEmitter for TestEmitter {
		fn Emit(&self, _Channel: &str, _Payload: Value) {}
	}

	#[test]
	fn Send_To_Reports_Queued_Full_And_Closed() {
		let (Tx, mut Rx) = channel(1);

		let Emitter: Arc<dyn RendererEmitter> = Arc::new(TestEmitter);

		assert_eq!(
			Send_To::Fn(&Tx, Emitter.clone(), "c".to_string(), "a".to_string()),
			Outcome::OutputChannelCoalesceOutcomeEnum::Queued
		);

		// The bounded queue is full: the caller falls back to inline emit.
		assert_eq!(
			Send_To::Fn(&Tx, Emitter.clone(), "c".to_string(), "b".to_string()),
			Outcome::OutputChannelCoalesceOutcomeEnum::Full
		);

		// Draining one slot makes room again.
		assert!(Rx.try_recv().is_ok());

		assert_eq!(
			Send_To::Fn(&Tx, Emitter.clone(), "c".to_string(), "c".to_string()),
			Outcome::OutputChannelCoalesceOutcomeEnum::Queued
		);

		drop(Rx);

		assert_eq!(
			Send_To::Fn(&Tx, Emitter, "c".to_string(), "d".to_string()),
			Outcome::OutputChannelCoalesceOutcomeEnum::Closed
		);
	}

	/// Every coalescer shares the one bounded queue capacity.
	#[test]
	fn QueueCapacityIsShared() {
		assert_eq!(
			super::Limit::Queue::Const,
			crate::Server::Notification::Actions::Support::Queue::Const
		);

		assert_eq!(crate::Server::Notification::Actions::Support::Queue::Const, 1024);
	}

	/// A burst of appends across channels coalesces into a few emits while
	/// preserving every queued byte, and the bounded queue reports `Full`
	/// instead of growing without limit.
	#[tokio::test]
	async fn Coalesces_Burst_Into_Few_Emits() {
		struct CountingEmitter {
			Count: AtomicUsize,

			Bytes: AtomicUsize,
		}

		impl RendererEmitter for CountingEmitter {
			fn Emit(&self, _Channel: &str, Payload: Value) {
				self.Count.fetch_add(1, Ordering::Relaxed);

				if let Some(Text) = V!(Payload |> Key("value") |> Texted) {
					self.Bytes.fetch_add(Text.len(), Ordering::Relaxed);
				}
			}
		}

		let Counter = Arc::new(CountingEmitter {
			Count: AtomicUsize::new(0),

			Bytes: AtomicUsize::new(0),
		});

		let Emitter: Arc<dyn RendererEmitter> = Counter.clone();

		let mut Queued = 0usize;

		let mut Queued_Bytes = 0usize;

		let mut Full = 0usize;

		for Index in 0..1000 {
			let Text = format!("line {Index}\n");

			match Submit::Fn(
				Emitter.clone(),
				format!("c{}", Index % 4),
				Text.clone(),
			) {
				Outcome::OutputChannelCoalesceOutcomeEnum::Queued => {
					Queued += 1;

					Queued_Bytes += Text.len();
				},

				Outcome::OutputChannelCoalesceOutcomeEnum::Full => {
					Full += 1;
				},

				Outcome::OutputChannelCoalesceOutcomeEnum::Disabled
				| Outcome::OutputChannelCoalesceOutcomeEnum::Closed => {},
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

		assert!(Emits > 0, "queued text must be flushed");

		assert_eq!(
			Counter.Bytes.load(Ordering::Relaxed),
			Queued_Bytes,
			"no queued byte may be dropped"
		);

		assert!(
			Emits < Queued,
			"burst must coalesce ({Emits} emits for {Queued} appends)"
		);

		use std::sync::atomic::{AtomicUsize, Ordering};
	}

	use std::sync::Arc;

	use serde_json::Value;
	use tokio::sync::mpsc::channel;

	use super::{Outcome, Send_To, Submit};
	use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
}

use std::sync::Arc;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
