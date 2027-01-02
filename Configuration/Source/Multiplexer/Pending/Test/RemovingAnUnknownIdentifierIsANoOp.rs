//! # Vine::Multiplexer::State::Pending::Test::RemovingAnUnknownIdentifierIsANoOp: removing an unknown identifier is a no-op

#[test]
fn Fn() {
	let Pending = Pending::New(1);

	assert!(Pending.Remove(99).is_none());

	assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
}

use std::sync::atomic::Ordering;

use super::super::MultiplexerPending as Pending;
