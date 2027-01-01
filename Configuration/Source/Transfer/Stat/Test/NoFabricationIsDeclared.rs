//! # Vine::Transfer::Stat::Test::NoFabricationIsDeclared: the obligations forbid fabricating absent values and misreporting links

/// The obligations forbid fabricating absent values and misreporting links.
#[test]
fn Fn() {
	let Obligations = Schema::StatResponse.Obligations;

	assert!(
		Obligations
			.iter()
			.any(|Row| Row.Duty == Obligation::Enum::ReportAbsent)
	);

	assert!(
		Obligations
			.iter()
			.any(|Row| Row.Duty == Obligation::Enum::LinkIsNotFile)
	);
}

use super::super::Schema::{self, Obligation};
