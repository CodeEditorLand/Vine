//! # Vine::Transfer::Stat::Test::SizeIsBytesAndMtimeIsMilliseconds: `Size` is measured in bytes and `Mtime` in milliseconds

/// `Size` is measured in bytes and `Mtime` in milliseconds.
#[test]
fn Fn() {

	assert!(
		Field::Const::Const
			.iter()
			.find(|Item| Item.Wire == "Size")
			.unwrap()
			.Unit
			.starts_with("bytes")
	);

	assert!(
		Field::Const::Const
			.iter()
			.find(|Item| Item.Wire == "Mtime")
			.unwrap()
			.Unit
			.starts_with("milliseconds")
	);
}

use super::super::Field;
