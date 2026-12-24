//! # Vine::Transfer::Uint64::Test::Canonical::ZeroIsCanonical: `"0"` is accepted as canonical zero

use super::super::super::Parse;

/// `"0"` is accepted as canonical zero.
#[test]
fn Fn() {
	assert_eq!(Parse::Fn("0"), Ok(0));
}
