//! # Vine::Multiplexer::State::Pending::Test::DuplicateIdentifierIsRefusedWithoutReplacingTheLiveEntry: a duplicate identifier is refused and the live waiter stays reachable

#[test]
fn Fn() {
	let Pending = Pending::New(2);

	let (FirstSender, FirstReceiver) = oneshot::channel();

	let _First = Pending.TryInsert(1, FirstSender).expect("first admitted");

	let (SecondSender, mut SecondReceiver) = oneshot::channel();

	assert!(
		Pending.TryInsert(1, SecondSender).is_none(),
		"the duplicate identifier must be refused"
	);

	assert_eq!(Pending.Len(), 1);

	assert_eq!(Pending.Used.load(Ordering::Acquire), 1);

	Pending
		.Remove(1)
		.expect("the original entry survived")
		.send(Response())
		.expect("the original receiver is alive");

	assert!(FirstReceiver.blocking_recv().is_ok());

	assert!(
		SecondReceiver.try_recv().is_err(),
		"the refused sender must have been dropped"
	);
}

use std::sync::atomic::Ordering;

use tokio::sync::oneshot;

use super::{
	super::MultiplexerPending as Pending,
	Support::Response::Fn as Response,
};
