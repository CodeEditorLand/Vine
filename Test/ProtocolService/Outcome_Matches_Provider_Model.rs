//! # ProtocolService::Outcome_Matches_Provider_Model: the outcome mapping matches the provider model for discard, relay, native, passthrough and other

#[test]
fn Fn() {
	assert_eq!(Outcome("Discard", "X"), "");

	assert_eq!(Outcome("Relay", "X"), "Relay:X");

	assert_eq!(Outcome("Native", "X"), "Native:X");

	assert_eq!(Outcome("Passthrough", "X"), "Passthrough:X");

	assert_eq!(Outcome("Other", "X"), "Passthrough:X");
}

use Vine::ProtocolService::Outcome::Fn as Outcome;
