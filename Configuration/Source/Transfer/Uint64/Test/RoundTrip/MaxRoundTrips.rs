//! # Vine::Transfer::Uint64::Test::RoundTrip::MaxRoundTrips: `u64::MAX` formats and parses back unchanged

/// `u64::MAX` formats and parses back unchanged.
#[test]
fn Fn() {
	let Max = u64::MAX;

	assert_eq!(Parse::Fn(&Format::Fn(Max)), Ok(Max));
}

use super::super::super::Format;

use super::super::super::Parse;
