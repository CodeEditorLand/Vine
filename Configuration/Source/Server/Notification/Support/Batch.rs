//! # Vine::Server::Notification::Support::Batch: bounded collection, bounded latency
//!
//! ## Contract
//!
//! - `Collect(<Receiver>, <Policy>, <SizeOf>) -> Option<(Vec<Item>, Reason)>`:
//!   waits for the first item, drains only items already queued with
//!   `try_recv`, then waits until `MaxDelay`, `MaxItems`, `MaxBytes`, or a
//!   closed channel; returns the batch and why it stopped.
//! - `OwnerKey(<Emitter>) -> usize`: stable pointer identity for one `Arc<dyn
//!   RendererEmitter>` so coalescer buffers keyed by it do not merge or
//!   cross-route two hosts.
//! - `Estimate(<Value>) -> usize`: bounded size estimate for a JSON value (text
//!   plus structural overhead) without serialising it again.
//! - `MUST` treat `MaxItems` and `MaxBytes` as hard stopping ceilings; both are
//!   checked as items are pushed.
//! - Refuses an unbounded batch: `MaxItems` and `MaxBytes` stop collection
//!   (mechanism: loop bounds and early returns).
//! - Refuses a silent drop: a closed channel returns buffered items with
//!   `Reason::Closed` (mechanism: `TryRecvError::Disconnected` / `recv`
//!   `None`).
//!
//! ## Limits
//!
//! - `MaxBytes` is a stopping ceiling, not a batch-size bound: the first item
//!   and the item that crosses the ceiling are included even when they exceed
//!   it.
//! - Does not serialise values or compute exact encoded sizes; `Estimate` is an
//!   approximation and `SizeOf` is supplied by the caller.
//! - Does not apply a domain reducer or emit; the caller does.
//! - `Collect` returns `None` only when the channel is closed and no item was
//!   waiting.
//!
//! Because: `recv_many` waits when the queue is empty, so the drain step
//! blocked until a second item arrived; `try_recv` drains only what is queued.

use std::{future::Future, pin::Pin, time::Duration};

use tokio::sync::mpsc::{Receiver, UnboundedReceiver, error::TryRecvError};

use crate::Host::RendererEmitter;

/// A receiver the batch collector can read from: both the bounded and the
/// unbounded tokio mpsc receivers implement it.
pub trait Source<Item> {

	/// Wait for the next item; `None` when the channel is closed and empty.
	fn Recv<'A>(
		&'A mut self,
	) -> Pin<Box<dyn Future<Output = Option<Item>> + Send + 'A>>;

	/// Take an already-queued item without waiting.
	fn Try_Recv(&mut self) -> Result<Item, TryRecvError>;
}

impl<Item:Send + 'static> Source<Item> for UnboundedReceiver<Item> {

	fn Recv<'A>(
		&'A mut self,
	) -> Pin<Box<dyn Future<Output = Option<Item>> + Send + 'A>> {
		Box::pin(UnboundedReceiver::recv(self))
	}

	fn Try_Recv(&mut self) -> Result<Item, TryRecvError> {
		UnboundedReceiver::try_recv(self)
	}
}

impl<Item:Send + 'static> Source<Item> for Receiver<Item> {

	fn Recv<'A>(
		&'A mut self,
	) -> Pin<Box<dyn Future<Output = Option<Item>> + Send + 'A>> {
		Box::pin(Receiver::recv(self))
	}

	fn Try_Recv(&mut self) -> Result<Item, TryRecvError> {
		Receiver::try_recv(self)
	}
}

/// The limits one coalescer applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {

	/// The largest number of items in one batch.
	pub MaxItems:usize,

	/// The largest total item size in one batch.
	pub MaxBytes:usize,

	/// The longest time the first item may wait for the batch to stop.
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
pub async fn Collect<Item, R:Source<Item>>(
	Receiver:&mut R,

	Policy:&Policy,

	SizeOf:impl Fn(&Item) -> usize,
) -> Option<(Vec<Item>, Reason)> {

	let First = Receiver.Recv().await?;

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
			match Receiver.Try_Recv() {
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

			Received = Receiver.Recv() => match Received {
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

		serde_json::Value::Object(Field) => {
			2 + Field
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

	/// A test policy with wide limits and a short delay.
	fn Policy() -> Policy {
		Policy {
			MaxBytes:1 << 20,

			MaxDelay:Duration::from_millis(25),

			MaxItems:4096,
		}
	}

	/// A lone item flushes at the delay deadline, not before and not by
	/// waiting for a second item.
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

	/// Items already queued drain immediately; the window only bounds the wait.
	#[tokio::test]
	async fn QueuedItemsDrainWithoutWaitingForTheWindow() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		for Value in 1..=3 {
			Tx.send(Value).expect("sent");
		}

		let Slow = Policy {
			MaxBytes:1 << 20,

			MaxDelay:Duration::from_millis(50),

			MaxItems:4096,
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

	/// The item budget stops the batch at `MaxItems` with `Reason::Items`.
	#[tokio::test]
	async fn TheItemBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		for Value in 1..=5 {
			Tx.send(Value).expect("sent");
		}

		let Tight = Policy {
			MaxBytes:1 << 20,

			MaxDelay:Duration::from_secs(5),

			MaxItems:2,
		};

		let (Batch, Reason) =
			Collect(&mut Rx, &Tight, |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2]);

		assert_eq!(Reason, Reason::Items);
	}

	/// The byte budget stops the batch at `MaxBytes` with `Reason::Bytes`.
	#[tokio::test]
	async fn TheByteBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<Vec<u8>>();

		for _ in 0..5 {
			Tx.send(vec![0u8; 3]).expect("sent");
		}

		let ByteBound = Policy {
			MaxBytes:6,

			MaxDelay:Duration::from_secs(5),

			MaxItems:4096,
		};

		let (Batch, Reason) = Collect(&mut Rx, &ByteBound, |Item| Item.len())
			.await
			.expect("batch");

		assert_eq!(Batch.len(), 2);

		assert_eq!(Reason, Reason::Bytes);
	}

	/// A closed channel returns the buffered items with `Reason::Closed`.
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

	/// A closed empty channel returns `None`.
	#[tokio::test]
	async fn AnEmptyClosedChannelReturnsNothing() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		drop(Tx);

		assert!(Collect(&mut Rx, &Policy(), |_| 0).await.is_none());
	}

	/// A bounded receiver drains every queued item and reports closure.
	#[tokio::test]
	async fn BoundedReceiverDrainsQueuedItemsThenCloses() {
		let (Tx, mut Rx) = tokio::sync::mpsc::channel::<u64>(4);

		for Value in 1..=3 {
			Tx.try_send(Value).expect("queued");
		}

		drop(Tx);

		let (Items, Reason_) =
			Collect(&mut Rx, &Policy(), |_| 0).await.expect("batch");

		assert_eq!(Items, vec![1, 2, 3]);

		assert_eq!(Reason_, Reason::Closed);
	}

	/// Distinct emitters have distinct owner keys; cloning an `Arc` keeps the
	/// key.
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
