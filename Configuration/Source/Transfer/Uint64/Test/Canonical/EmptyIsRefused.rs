//! # Vine::Transfer::Uint64::Test::Canonical::EmptyIsRefused: an empty string is refused as non-canonical

/// An empty string is refused as non-canonical.
#[test]
fn Fn() {

	assert!(Parse::Fn("").is_err());
}

use super::super::super::Parse;
