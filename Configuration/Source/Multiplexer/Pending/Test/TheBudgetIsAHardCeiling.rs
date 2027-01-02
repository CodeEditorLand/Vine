//! # Vine::Multiplexer::State::Pending::Test::TheBudgetIsAHardCeiling: the pending budget is a hard ceiling

#[test]
fn Fn() {
	let Pending = Pending::New(2);

	let _First = Pending.TryInsert(1, oneshot::channel().0).expect("first");

	let _Second = Pending.TryInsert(2, oneshot::channel().0).expect("second");

	assert!(Pending.TryInsert(3, oneshot::channel().0).is_none());

	assert_eq!(Pending.Len(), 2);
}

use tokio::sync::oneshot;

use super::super::MultiplexerPending as Pending;
