//! # Vine::Transfer::Stat::Test::RecordCoversEveryWireFieldExactlyOnce: the record lists each `StatResponse` wire field exactly once in order

/// The record lists each `StatResponse` wire field exactly once in order.
#[test]
fn Fn() {
	let Wire:Vec<String> =
		StatField().iter().map(|Item| Item.Name.clone()).collect();

	let Recorded:Vec<String> =
		Schema::StatResponse
 			.Fields
 			.iter()
 			.map(|Item| Item.Wire.As_Str().to_string())
 			.collect();

	assert_eq!(Wire, Recorded);
}

use super::{super::Schema, Support::StatField::Fn as StatField};
