//! # ProtocolService::Outcome_Matches_Provider_Model: outcome matches provider model

#[test]
fn Fn() {
	assert_eq!(Outcome("Discard", "X"), "");

	assert_eq!(Outcome("Relay", "X"), "Relay:X");

	assert_eq!(Outcome("Native", "X"), "Native:X");

	assert_eq!(Outcome("Passthrough", "X"), "Passthrough:X");

	assert_eq!(Outcome("Other", "X"), "Passthrough:X");
}

use Vine::ProtocolService::Outcome::Fn as Outcome;
