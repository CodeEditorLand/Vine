//! # Vine::Transfer::Stat::Test::NoFabricationIsDeclared: the obligations forbid fabricating absent values and misreporting links

use super::super::Obligations;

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
