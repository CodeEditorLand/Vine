//! # Vine::Transfer::Envelope::Test::MethodBoundariesAreOneAndOneTwentyEight: method lengths 1 and 128 are accepted; 0 and 129 are refused

/// Method lengths 1 and 128 are accepted; 0 and 129 are refused.
#[test]
fn Fn() {

	assert!(ValidateMethod::Fn("m").is_ok());

	assert!(ValidateMethod::Fn(&"m".repeat(128)).is_ok());

	assert!(ValidateMethod::Fn("").is_err());

	assert!(ValidateMethod::Fn(&"m".repeat(129)).is_err());
}

use super::super::ValidateMethod;
