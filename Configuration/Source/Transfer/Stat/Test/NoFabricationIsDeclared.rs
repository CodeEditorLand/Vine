//! # Vine::Transfer::Stat::Test::NoFabricationIsDeclared: the obligations forbid fabricating absent values and misreporting links

/// The obligations forbid fabricating absent values and misreporting links.
#[test]
fn Fn() {
	assert!(
		Obligations::Const.iter().any(|Rule| Rule.contains("never zero"))
	);

	assert!(
		Obligations::Const
			.iter()
			.any(|Rule| Rule.contains("not reported as a regular file"))
	);
}

use super::super::Obligations;
