//! # Vine::Policy::Test::TheTimeoutIsTheDefaultTheClientUses: the request timeout is the default the client uses

#[test]
fn Fn() {

	assert_eq!(RequestTimeoutMs::Const, 5_000);
}

use super::super::Transport::RequestTimeoutMs;
