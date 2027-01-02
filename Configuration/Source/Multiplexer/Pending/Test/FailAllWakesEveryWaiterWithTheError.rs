//! # Vine::Multiplexer::State::Pending::Test::FailAllWakesEveryWaiterWithTheError: `FailAll` wakes every waiter with the error

#[test]
fn Fn() {
	let Pending = Pending::New(4);

	let (FirstSender, mut FirstReceiver) = oneshot::channel();

	let (SecondSender, mut SecondReceiver) = oneshot::channel();

	let _First = Pending.TryInsert(1, FirstSender).expect("first");

	let _Second = Pending.TryInsert(2, SecondSender).expect("second");

	Pending.FailAll(-32099, "stream closed");

	assert_eq!(
		FirstReceiver
			.try_recv()
			.expect("first woken")
			.error
			.as_ref()
			.map(|Error| Error.code),
		Some(-32099)
	);

	assert_eq!(
		SecondReceiver
			.try_recv()
			.expect("second woken")
			.error
			.as_ref()
			.map(|Error| Error.code),
		Some(-32099)
	);

	assert!(Pending.IsEmpty());
}

use tokio::sync::oneshot;

use super::super::MultiplexerPending as Pending;
