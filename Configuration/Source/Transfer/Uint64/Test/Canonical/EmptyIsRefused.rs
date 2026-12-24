//! # Vine::Transfer::Uint64::Test::Canonical::EmptyIsRefused: an empty string is refused as non-canonical

use super::super::super::Parse;

/// An empty string is refused as non-canonical.
#[test]
fn Fn() {
	assert!(Parse::Fn("").is_err());
}
