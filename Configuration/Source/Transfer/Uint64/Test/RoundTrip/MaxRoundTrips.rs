//! # Vine::Transfer::Uint64::Test::RoundTrip::MaxRoundTrips: `u64::MAX` formats and parses back unchanged

use super::super::super::Format;

use super::super::super::Parse;

/// `u64::MAX` formats and parses back unchanged.
#[test]
fn Fn() {
	let Max = u64::MAX;

	assert_eq!(Parse::Fn(&Format::Fn(Max)), Ok(Max));
}
