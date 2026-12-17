//! # Multiplexer::Pending: bounded pending requests with RAII cleanup
//!
//! ## What this is
//!
//! The correlation map from request identifier to the one-shot sender that
//! wakes the awaiting caller, plus the hard ceiling on how many entries may
//! exist at once.
//!
//! ## Why it exists
//!
//! The map used to be inserted into and removed from by hand on each exit path.
//! A future dropped while waiting for queue capacity skipped every removal, so
//! a cancelled or abandoned request left its entry (and its sender) behind. A
//! [`Lease`] removes the entry when it drops, which covers success, error,
//! timeout, cancellation and task abort with one rule.
//!
//! ## What it refuses
//!
//! - An unbounded map: [`Pending::TryInsert`] refuses once `Limit` entries are
//!   live, so a stalled peer cannot grow the map without bound.
//! - A double release: only [`Pending::Remove`] decrements the counter, and the
//!   lease calls exactly that.

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use bbtree::BBTreeMap;

use tokio::sync::oneshot;

use crate::Generated::GenericResponse;

/// The pending-request correlation map.
pub struct Pending {

	Map:BBTreeMap<u64, oneshot::Sender<GenericResponse>>,

	Limit:usize,

	Used:AtomicUsize,
}

/// One live pending entry. Dropping it removes the entry and frees its slot.
pub struct Lease {

	Pending:Arc<Pending>,

	Identifier:u64,
}

impl Pending {

	/// Create a map that admits at most `Limit` live entries.
	pub fn New(Limit:usize) -> Arc<Self> {
		Arc::new(Self { Map:BBTreeMap::new(), Limit, Used:AtomicUsize::new(0) })
	}

	/// Reserve a slot and insert the sender.
	///
	/// Returns `None` when the budget is exhausted; the caller refuses the
	/// request before anything is sent.
	pub fn TryInsert(
		self: &Arc<Self>,

		Identifier:u64,

		Sender:oneshot::Sender<GenericResponse>,
	) -> Option<Lease> {
		self.Used
			.try_update(Ordering::AcqRel, Ordering::Acquire, |Used| {
				if Used < self.Limit { Some(Used + 1) } else { None }
			})
			.ok()?;

		if self.Map.insert(Identifier, Sender).is_err() {
			self.Used.fetch_sub(1, Ordering::AcqRel);

			return None;
		}

		Some(Lease { Pending:self.clone(), Identifier })
	}

	/// Remove and return the sender for `Identifier`.
	pub fn Remove(
		&self,

		Identifier:u64,
	) -> Option<oneshot::Sender<GenericResponse>> {
		let Sender = self.Map.remove(&Identifier);

		if Sender.is_some() {
			self.Used.fetch_sub(1, Ordering::AcqRel);
		}

		Sender
	}

	/// Deliver one error response to every waiting caller and empty the map.
	pub fn FailAll(&self, Code:i32, Message:&str) {
		let mut Identifiers:Vec<u64> = Vec::new();

		let _ = self.Map.scan::<u64, ()>(.., |Key, _| {
			Identifiers.push(*Key);

			std::ops::ControlFlow::Continue(())
		});

		for Identifier in Identifiers {
			match self.Remove(Identifier) {
				Some(Sender) => {
					let _ = Sender.send(GenericResponse {
						request_identifier:Identifier,

						result:Vec::new(),

						error:Some(crate::Generated::RpcError {
							code:Code,

							message:Message.to_string(),

							data:Vec::new(),
						}),
					});
				},

				None => {},
			}
		}
	}

	/// The number of live entries.
	pub fn Len(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.Map.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// True when no request is waiting.
	pub fn IsEmpty(&self) -> bool { self.Map.is_empty() }
}

impl Drop for Lease {

	fn drop(&mut self) { self.Pending.Remove(self.Identifier); }
}

#[cfg(test)]
mod Tests {

	use super::*;

	fn Response() -> GenericResponse {
		GenericResponse { request_identifier:0, result:Vec::new(), error:None }
	}

	#[test]
	fn InsertAndRemoveReleasesTheSlot() {
		let Pending = Pending::New(1);

		let Lease =
			Pending.TryInsert(1, oneshot::channel().0).expect("admitted");

		assert_eq!(Pending.Len(), 1);

		drop(Lease);

		assert_eq!(Pending.Len(), 0);

		assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
	}

	#[test]
	fn TheBudgetIsAHardCeiling() {
		let Pending = Pending::New(2);

		let _First = Pending.TryInsert(1, oneshot::channel().0).expect("first");

		let _Second =
			Pending.TryInsert(2, oneshot::channel().0).expect("second");

		assert!(Pending.TryInsert(3, oneshot::channel().0).is_none());

		assert_eq!(Pending.Len(), 2);
	}

	#[test]
	fn DroppingTheReceiverDoesNotLeakTheSlot() {
		let Pending = Pending::New(1);

		let (Sender, Receiver) = oneshot::channel();

		let Lease = Pending.TryInsert(7, Sender).expect("admitted");

		drop(Receiver);

		drop(Lease);

		assert!(Pending.TryInsert(8, oneshot::channel().0).is_some());
	}

	#[test]
	fn FailAllWakesEveryWaiterWithTheError() {
		let Pending = Pending::New(4);

		let (FirstSender, mut FirstReceiver) = oneshot::channel();

		let (SecondSender, mut SecondReceiver) = oneshot::channel();

		let _First = Pending.TryInsert(1, FirstSender).expect("first");

		let _Second = Pending.TryInsert(2, SecondSender).expect("second");

		Pending.FailAll(-32099, "stream closed");

		let First = FirstReceiver.try_recv().expect("first woken");

		let Second = SecondReceiver.try_recv().expect("second woken");

		assert_eq!(First.error.as_ref().map(|Error| Error.code), Some(-32099));

		assert_eq!(Second.error.as_ref().map(|Error| Error.code), Some(-32099));

		assert!(Pending.IsEmpty());
	}

	#[test]
	fn RemovingAnUnknownIdentifierIsANoOp() {
		let Pending = Pending::New(1);

		assert!(Pending.Remove(99).is_none());

		assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
	}

	#[test]
	fn AResponseCanBeDeliveredThroughTheLease() {
		let Pending = Pending::New(1);

		let (Sender, Receiver) = oneshot::channel();

		let _Lease = Pending.TryInsert(1, Sender).expect("admitted");

		let Delivered = Pending.Remove(1).expect("present");

		Delivered.send(Response()).expect("receiver alive");

		assert!(Receiver.blocking_recv().is_ok());
	}
}
