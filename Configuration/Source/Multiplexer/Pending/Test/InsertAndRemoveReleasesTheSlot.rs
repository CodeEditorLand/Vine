//! # Vine::Multiplexer::State::Pending::Test::InsertAndRemoveReleasesTheSlot: inserting and removing an entry releases its slot

#[test]
fn Fn() {
	let Pending = Pending::New(1);

	let Lease = Pending.TryInsert(1, oneshot::channel().0).expect("admitted");

	assert_eq!(Pending.Len(), 1);

	drop(Lease);

	assert_eq!(Pending.Len(), 0);

	assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
}

use std::sync::atomic::Ordering;

use tokio::sync::oneshot;

use super::super::MultiplexerPending as Pending;
