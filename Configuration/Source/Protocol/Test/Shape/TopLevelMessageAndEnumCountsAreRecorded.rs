//! # Vine::Protocol::Test::Shape::TopLevelMessageAndEnumCountsAreRecorded: the top-level message and enum counts are recorded

#[test]
fn Fn() {

	let Files = Set();

	println!(
		"top-level: messages={} enums={}",

		Files[0].Body.Messages.len(),

		Files[0].Body.Enums.len()
	);

	assert_eq!(Files[0].Body.Messages.len(), 182);

	assert_eq!(Files[0].Body.Enums.len(), 3);
}

use super::super::Support::Set::Fn as Set;
