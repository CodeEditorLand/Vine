//! # Vine::Transfer::Uint64::Test::Canonical::SignIsRefused: a leading sign is refused as non-canonical

use super::super::super::Parse;

/// A leading sign is refused as non-canonical.
#[test]
fn Fn() {
	assert!(Parse::Fn("-1").is_err());

	assert!(Parse::Fn("+1").is_err());
}
