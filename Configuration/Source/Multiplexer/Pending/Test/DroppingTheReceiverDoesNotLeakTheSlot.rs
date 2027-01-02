//! # Vine::Multiplexer::State::Pending::Test::DroppingTheReceiverDoesNotLeakTheSlot: dropping the receiver does not leak the slot

#[test]
fn Fn() {
	let Pending = Pending::New(1);

	let (Sender, Receiver) = oneshot::channel();

	let Lease = Pending.TryInsert(7, Sender).expect("admitted");

	drop(Receiver);

	drop(Lease);

	assert!(Pending.TryInsert(8, oneshot::channel().0).is_some());
}

use tokio::sync::oneshot;

use super::super::MultiplexerPending as Pending;
