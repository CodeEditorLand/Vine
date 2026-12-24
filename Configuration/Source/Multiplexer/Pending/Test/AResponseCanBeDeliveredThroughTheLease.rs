//! # Vine::Multiplexer::Pending::Test::AResponseCanBeDeliveredThroughTheLease: a response can be delivered through the lease

use tokio::sync::oneshot;

use super::super::Struct as Pending;

use super::Support::Response::Fn as Response;

#[test]
fn Fn() {
	let Pending = Pending::New(1);

	let (Sender, Receiver) = oneshot::channel();

	let _Lease = Pending.TryInsert(1, Sender).expect("admitted");

	Pending
		.Remove(1)
		.expect("present")
		.send(Response())
		.expect("receiver alive");

	assert!(Receiver.blocking_recv().is_ok());
}
