//! # Notification::Support::Batch: bounded collection, bounded latency
//!
//! ## What this is
//!
//! [`Collect`] waits for the first item, then drains only what is already
//! queued and stops at the first of: the delay window, the item budget, the
//! byte budget, or a closed channel. It returns the collected items and why it
//! stopped; the caller applies its domain reducer and emits.
//!
//! ## Why it exists
//!
//! Every coalescer used `recv().await` followed by `recv_many(..).await`.
//! Tokio's `recv_many` waits when the queue is empty, so the "drain what is
//! already queued" step blocked until another item arrived, and the post-sleep
//! `recv_many` did the same. A solitary event was therefore held until a second
//! event appeared, instead of flushing at the window.
//!
//! ## What it refuses
//!
//! - An unbounded batch: [`Policy::MaxItems`] and [`Policy::MaxBytes`] are hard
//!   ceilings, not hints.
//! - A silent drop: a closed channel returns the buffered items with
//!   [`Reason::Closed`] so the caller can flush them.

use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, error::TryRecvError};

use crate::Host::RendererEmitter;

/// The limits one coalescer applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {

	/// The largest number of items in one batch.
	pub MaxItems:usize,

	/// The largest total item size in one batch.
	pub MaxBytes:usize,

	/// The longest time the first item may wait for company.
	pub MaxDelay:Duration,
}

/// Why a batch stopped collecting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {

	/// The delay window elapsed.
	Deadline,

	/// The item budget was reached.
	Items,

	/// The byte budget was reached.
	Bytes,

	/// The channel closed.
	Closed,
}

/// Collect one batch. Returns `None` only when the channel is closed and no
/// item was waiting.
pub async fn Collect<Item>(
	Receiver:&mut UnboundedReceiver<Item>,

	Policy:&Policy,

	SizeOf:impl Fn(&Item) -> usize,
) -> Option<(Vec<Item>, Reason)> {

	let First = Receiver.recv().await?;

	let Deadline = tokio::time::Instant::now() + Policy.MaxDelay;

	let mut Buffer:Vec<Item> = Vec::with_capacity(Policy.MaxItems.min(64));

	let mut TotalBytes = SizeOf(&First);

	Buffer.push(First);

	if TotalBytes >= Policy.MaxBytes {
		return Some((Buffer, Reason::Bytes));
	}

	let Reason = loop {
		// Drain only what is already queued: try_recv never waits.
		while Buffer.len() < Policy.MaxItems {
			match Receiver.try_recv() {
				Ok(Item) => {
					TotalBytes += SizeOf(&Item);

					Buffer.push(Item);

					if TotalBytes >= Policy.MaxBytes {
						return Some((Buffer, Reason::Bytes));
					}
				},

				Err(TryRecvError::Empty) => break,

				Err(TryRecvError::Disconnected) => {
					return Some((Buffer, Reason::Closed));
				},
			}
		}

		if Buffer.len() >= Policy.MaxItems {
			break Reason::Items;
		}

		// Wait for one more item or the window, whichever comes first.
		tokio::select! {
			biased;

			_ = tokio::time::sleep_until(Deadline) => break Reason::Deadline,

			Received = Receiver.recv() => match Received {
				Some(Item) => {
					TotalBytes += SizeOf(&Item);

					Buffer.push(Item);

					if TotalBytes >= Policy.MaxBytes {
						break Reason::Bytes;
					}
				},

				None => break Reason::Closed,
			},
		}
	};

	Some((Buffer, Reason))
}

/// A stable identity for one renderer emitter.
///
/// Buffers are keyed by this so two hosts sharing a coalescer cannot have their
/// events merged or routed to each other's emitter.
pub fn OwnerKey(Emitter:&std::sync::Arc<dyn RendererEmitter>) -> usize {

	std::sync::Arc::as_ptr(Emitter) as *const () as usize
}

/// A bounded size estimate for a JSON value, for byte budgets.
///
/// It counts the text and the structural overhead without serialising the value
/// a second time.
pub fn Estimate(Value:&serde_json::Value) -> usize {

	match Value {
		serde_json::Value::Null => 4,

		serde_json::Value::Bool(_) => 5,

		serde_json::Value::Number(_) => 8,

		serde_json::Value::String(Text) => Text.len() + 2,

		serde_json::Value::Array(Items) => {
			2 + Items.len() + Items.iter().map(Estimate).sum::<usize>()
		},

		serde_json::Value::Object(Fields) => {
			2 + Fields
				.iter()
				.map(|(Key, Value)| Key.len() + Estimate(Value) + 4)
				.sum::<usize>()
		},
	}
}

#[cfg(test)]
mod Tests {

	use std::sync::Arc;

	use tokio::sync::mpsc::unbounded_channel;

	use super::*;

	fn Policy() -> Policy {
		Policy {
			MaxItems:4096,

			MaxBytes:1 << 20,

			MaxDelay:Duration::from_millis(25),
		}
	}

	#[tokio::test]
	async fn ALoneItemFlushesAtTheDeadline() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		Tx.send(1).expect("sent");

		let Started = tokio::time::Instant::now();

		let (Batch, Reason) =
			Collect(&mut Rx, &Policy(), |_| 0).await.expect("one batch");

		let Elapsed = Started.elapsed();

		assert_eq!(Batch, vec![1]);

		assert_eq!(Reason, Reason::Deadline);

		// It must not wait for a second item, and it must not return before
		// the window.
		assert!(Elapsed >= Duration::from_millis(20), "{:?}", Elapsed);

		assert!(Elapsed < Duration::from_millis(500), "{:?}", Elapsed);
	}

	#[tokio::test]
	async fn QueuedItemsDrainWithoutWaitingForTheWindow() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		for Value in 1..=3 {
			Tx.send(Value).expect("sent");
		}

		let Slow = Policy {
			MaxItems:4096,

			MaxBytes:1 << 20,

			MaxDelay:Duration::from_millis(50),
		};

		let Started = tokio::time::Instant::now();

		let (Batch, Reason) =
			Collect(&mut Rx, &Slow, |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2, 3]);

		assert_eq!(Reason, Reason::Deadline);

		// All three were already queued, so the batch is complete; the window
		// bounds the wait rather than being extended by a missing item.
		assert!(Started.elapsed() < Duration::from_millis(500));
	}

	#[tokio::test]
	async fn TheItemBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		for Value in 1..=5 {
			Tx.send(Value).expect("sent");
		}

		let Tight = Policy {
			MaxItems:2,

			MaxBytes:1 << 20,

			MaxDelay:Duration::from_secs(5),
		};

		let (Batch, Reason) =
			Collect(&mut Rx, &Tight, |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2]);

		assert_eq!(Reason, Reason::Items);
	}

	#[tokio::test]
	async fn TheByteBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<Vec<u8>>();

		for _ in 0..5 {
			Tx.send(vec![0u8; 3]).expect("sent");
		}

		let ByteBound = Policy {
			MaxItems:4096,

			MaxBytes:6,

			MaxDelay:Duration::from_secs(5),
		};

		let (Batch, Reason) = Collect(&mut Rx, &ByteBound, |Item| Item.len())
			.await
			.expect("batch");

		assert_eq!(Batch.len(), 2);

		assert_eq!(Reason, Reason::Bytes);
	}

	#[tokio::test]
	async fn AClosedChannelReturnsWhatWasBuffered() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		Tx.send(1).expect("sent");

		Tx.send(2).expect("sent");

		drop(Tx);

		let (Batch, Reason) =
			Collect(&mut Rx, &Policy(), |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2]);

		assert_eq!(Reason, Reason::Closed);
	}

	#[tokio::test]
	async fn AnEmptyClosedChannelReturnsNothing() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		drop(Tx);

		assert!(Collect(&mut Rx, &Policy(), |_| 0).await.is_none());
	}

	#[test]
	fn DifferentEmittersHaveDifferentOwnerKeys() {
		struct Emitter(&'static str);

		impl RendererEmitter for Emitter {
			fn Emit(&self, _Channel:&str, _Payload:serde_json::Value) {}
		}

		let First:Arc<dyn RendererEmitter> = Arc::new(Emitter("a"));

		let Second:Arc<dyn RendererEmitter> = Arc::new(Emitter("b"));

		assert_ne!(OwnerKey(&First), OwnerKey(&Second));

		assert_eq!(OwnerKey(&First), OwnerKey(&First.clone()));
	}
}
