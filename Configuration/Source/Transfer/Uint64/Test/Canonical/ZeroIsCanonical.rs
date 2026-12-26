//! # Vine::Transfer::Uint64::Test::Canonical::ZeroIsCanonical: `"0"` is accepted as canonical zero

/// `"0"` is accepted as canonical zero.
#[test]
fn Fn() {

	assert_eq!(Parse::Fn("0"), Ok(0));
}

use super::super::super::Parse;
