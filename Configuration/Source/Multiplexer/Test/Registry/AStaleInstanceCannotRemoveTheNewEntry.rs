//! # Vine::Multiplexer::Test::Registry::AStaleInstanceCannotRemoveTheNewEntry: a stale instance cannot remove the new registry entry

#[test]
fn Fn() {

	let Old = Fixture("cocoon-main");

	let New = Fixture("cocoon-main");

	let _ = MULTIPLEXERS.insert("cocoon-main".to_string(), New.clone());

	MultiplexerMultiplexer::DeregisterIf("cocoon-main", &Old);

	assert!(
		MULTIPLEXERS
			.read("cocoon-main", |_, Entry| Arc::ptr_eq(Entry, &New))
			.unwrap_or(false),

		"the old instance removed the new generation"
	);

	MultiplexerMultiplexer::DeregisterIf("cocoon-main", &New);

	assert!(!MULTIPLEXERS.contains_key("cocoon-main"));
}

use std::sync::Arc;

use super::super::{
	super::{
		Multiplexer::MultiplexerMultiplexer,
		Registry::Multiplexers::Const as MULTIPLEXERS,
	},
	Support::Fixture::Fn as Fixture,
};
