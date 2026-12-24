//! # Vine::Transfer::Uint64::Test::Canonical::NonDigitIsRefused: scientific notation is refused as non-canonical

use super::super::super::Parse;

/// Scientific notation is refused as non-canonical.
#[test]
fn Fn() {
	assert!(Parse::Fn("1e3").is_err());
}
