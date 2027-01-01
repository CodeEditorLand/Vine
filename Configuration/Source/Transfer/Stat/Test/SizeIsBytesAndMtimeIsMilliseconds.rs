//! # Vine::Transfer::Stat::Test::SizeIsBytesAndMtimeIsMilliseconds: `Size` is measured in bytes and `Mtime` in milliseconds

/// `Size` is measured in bytes and `Mtime` in milliseconds.
#[test]
fn Fn() {

	let Fields = Schema::StatResponse.Fields;

	assert_eq!(
		Fields
			.iter()
			.find(|Row| Row.Wire == WireField::Enum::Size)
			.expect("Size row")
			.Unit,

		Unit::Enum::Bytes
	);

	assert_eq!(
		Fields
			.iter()
			.find(|Row| Row.Wire == WireField::Enum::Mtime)
			.expect("Mtime row")
			.Unit,

		Unit::Enum::Milliseconds
	);
}

use super::super::Schema::{self, Unit, WireField};
