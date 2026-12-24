//! # Vine::Transfer::Uint64::Test::Canonical::WhitespaceIsRefused: leading or trailing whitespace is refused as non-canonical

use super::super::super::Parse;

/// Leading or trailing whitespace is refused as non-canonical.
#[test]
fn Fn() {
	assert!(Parse::Fn(" 1").is_err());

	assert!(Parse::Fn("1 ").is_err());
}
