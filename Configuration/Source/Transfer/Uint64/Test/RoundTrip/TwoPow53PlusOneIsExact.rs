//! # Vine::Transfer::Uint64::Test::RoundTrip::TwoPow53PlusOneIsExact: a value above 2^53-1 round-trips exactly through decimal text

/// A value above 2^53-1 round-trips exactly through decimal text.
#[test]
fn Fn() {
	let Value = MaxSafeInteger::Const + 2;

	assert_eq!(Parse::Fn("9007199254740993"), Ok(Value));

	assert_eq!(Format::Fn(Value), "9007199254740993");
}

use super::super::super::Format;

use super::super::super::MaxSafeInteger;

use super::super::super::Parse;
