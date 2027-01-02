//! # Vine::Server::Notification::Actions::Support::Batch::Collect: collect one batch
//!
//! ## Contract
//!
//! - `Fn(<Receiver>, <Policy>, <SizeOf>) -> Option<(Vec<Item>, Reason)>`: waits
//!   for the first item, drains only items already queued with `try_recv`, then
//!   waits until `MaxDelay`, `MaxItems`, `MaxBytes`, or a closed channel;
//!   returns the batch and why it stopped.
//! - `MUST` treat `MaxItems` and `MaxBytes` as hard stopping ceilings; both are
//!   checked as items are pushed.
//! - Refuses a silent drop: a closed channel returns buffered items with
//!   `Reason::BatchReason::Closed`.
//!
//! ## Limits
//!
//! - `MaxBytes` is a stopping ceiling, not a batch-size bound: the first item
//!   and the item that crosses the ceiling are included even when they exceed
//!   it.
//! - Returns `None` only when the channel is closed and no item was waiting.

/// Collect one batch. Returns `None` only when the channel is closed and no
/// item was waiting.
pub async fn Fn<Item, R: SourceTrait<Item>>(
	Receiver: &mut R,

	Policy: &Policy::BatchPolicyRow,

	SizeOf: impl Fn(&Item) -> usize,
) -> Option<(Vec<Item>, Reason::BatchReason)> {
	let First = Receiver.Recv().await?;

	let Deadline = tokio::time::sleep(Policy.MaxDelay);

	tokio::pin!(Deadline);

	let mut Buffer: Vec<Item> = Vec::with_capacity(Policy.MaxItems.min(64));

	let mut TotalBytes = SizeOf(&First);

	Buffer.push(First);

	if TotalBytes >= Policy.MaxBytes {
		return Some((Buffer, Reason::BatchReason::Bytes));
	}

	let Reason = loop {
		// Drain only what is already queued: try_recv never waits.
		while Buffer.len() < Policy.MaxItems {
			match Receiver.Try_Recv() {
				Ok(Item) => {
					TotalBytes += SizeOf(&Item);

					Buffer.push(Item);

					if TotalBytes >= Policy.MaxBytes {
						return Some((Buffer, Reason::BatchReason::Bytes));
					}
				},

				Err(TryRecvError::Empty) => break,

				Err(TryRecvError::Disconnected) => {
					return Some((Buffer, Reason::BatchReason::Closed));
				},
			}
		}

		if Buffer.len() >= Policy.MaxItems {
			break Reason::BatchReason::Items;
		}

		// Wait for one more item or the window, whichever comes first.
		tokio::select! {
			biased;

			_ = &mut Deadline => break Reason::BatchReason::Deadline,

			Received = Receiver.Recv() => match Received {
				Some(Item) => {
					TotalBytes += SizeOf(&Item);

					Buffer.push(Item);

					if TotalBytes >= Policy.MaxBytes {
						break Reason::BatchReason::Bytes;
					}
				},

				None => break Reason::BatchReason::Closed,
			},
		}
	};

	Some((Buffer, Reason))
}

#[cfg(test)]
mod Tests {
	/// A test policy with wide limits and a short delay.
	fn TestPolicy() -> Policy::BatchPolicyRow {
		Policy::BatchPolicyRow {
			MaxBytes: 1 << 20,

			MaxDelay: Duration::from_millis(25),

			MaxItems: 4096,
		}
	}

	/// A lone item flushes at the delay deadline, not before and not by
	/// waiting for a second item.
	#[tokio::test]
	async fn ALoneItemFlushesAtTheDeadline() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		Tx.send(1).expect("sent");

		let Started = Hosted::Time::System_Clock::System_Clock::Instant_Now();

		let (Batch, Reason) =
			Collect(&mut Rx, &TestPolicy(), |_| 0).await.expect("one batch");

		let Elapsed = Started.elapsed();

		assert_eq!(Batch, vec![1]);

		assert_eq!(Reason, Reason::BatchReason::Deadline);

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

		let Slow = Policy::BatchPolicyRow {
			MaxBytes: 1 << 20,

			MaxDelay: Duration::from_millis(50),

			MaxItems: 4096,
		};

		let Started = Hosted::Time::System_Clock::System_Clock::Instant_Now();

		let (Batch, Reason) =
			Collect(&mut Rx, &Slow, |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2, 3]);

		assert_eq!(Reason, Reason::BatchReason::Deadline);

		// All three were already queued, so the batch is complete; the window
		// bounds the wait rather than being extended by a missing item.
		assert!(Started.elapsed() < Duration::from_millis(500));
	}

	/// The item budget stops the batch at `MaxItems` with
	/// `Reason::BatchReason::Items`.
	#[tokio::test]
	async fn TheItemBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		for Value in 1..=5 {
			Tx.send(Value).expect("sent");
		}

		let Tight = Policy::BatchPolicyRow {
			MaxBytes: 1 << 20,

			MaxDelay: Duration::from_secs(5),

			MaxItems: 2,
		};

		let (Batch, Reason) =
			Collect(&mut Rx, &Tight, |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2]);

		assert_eq!(Reason, Reason::BatchReason::Items);
	}

	/// The byte budget stops the batch at `MaxBytes` with
	/// `Reason::BatchReason::Bytes`.
	#[tokio::test]
	async fn TheByteBudgetStopsTheBatch() {
		let (Tx, mut Rx) = unbounded_channel::<Vec<u8>>();

		for _ in 0..5 {
			Tx.send(vec![0u8; 3]).expect("sent");
		}

		let ByteBound = Policy::BatchPolicyRow {
			MaxBytes: 6,

			MaxDelay: Duration::from_secs(5),

			MaxItems: 4096,
		};

		let (Batch, Reason) = Collect(&mut Rx, &ByteBound, |Item| Item.len())
			.await
			.expect("batch");

		assert_eq!(Batch.len(), 2);

		assert_eq!(Reason, Reason::BatchReason::Bytes);
	}

	/// A closed channel returns the buffered items with
	/// `Reason::BatchReason::Closed`.
	#[tokio::test]
	async fn AClosedChannelReturnsWhatWasBuffered() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		Tx.send(1).expect("sent");

		Tx.send(2).expect("sent");

		drop(Tx);

		let (Batch, Reason) =
			Collect(&mut Rx, &TestPolicy(), |_| 0).await.expect("batch");

		assert_eq!(Batch, vec![1, 2]);

		assert_eq!(Reason, Reason::BatchReason::Closed);
	}

	/// A closed empty channel returns `None`.
	#[tokio::test]
	async fn AnEmptyClosedChannelReturnsNothing() {
		let (Tx, mut Rx) = unbounded_channel::<u64>();

		drop(Tx);

		assert!(Collect(&mut Rx, &TestPolicy(), |_| 0).await.is_none());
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
			Collect(&mut Rx, &TestPolicy(), |_| 0).await.expect("batch");

		assert_eq!(Items, vec![1, 2, 3]);

		assert_eq!(Reason_, Reason::BatchReason::Closed);
	}

	/// Distinct emitters have distinct owner keys; cloning an `Arc` keeps the
	/// key.
	#[test]
	fn DifferentEmittersHaveDifferentOwnerKeys() {
		struct Emitter(&'static str);

		impl RendererEmitter for Emitter {
			fn Emit(&self, _Channel: &str, _Payload: serde_json::Value) {}
		}

		let First: Arc<dyn RendererEmitter> = Arc::new(Emitter("a"));

		let Second: Arc<dyn RendererEmitter> = Arc::new(Emitter("b"));

		assert_ne!(OwnerKey::Fn(&First), OwnerKey::Fn(&Second));

		assert_eq!(OwnerKey::Fn(&First), OwnerKey::Fn(&First.clone()));
	}

	use std::{sync::Arc, time::Duration};

	use tokio::sync::mpsc::unbounded_channel;

	use super::{
		super::{OwnerKey, Policy, Reason},
		Fn as Collect,
	};
	use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
}

use tokio::sync::mpsc::error::TryRecvError;

use super::{Policy, Reason, Source, Source::BatchSourceTrait as SourceTrait};
