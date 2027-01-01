//! # Vine::Transfer::Stat::Test::EveryFieldHasASemanticMeaningAndUnit: every recorded field carries a non-empty semantic meaning and unit

/// Every recorded field carries a non-empty semantic meaning and unit.
#[test]
fn Fn() {

	for Row in Schema::StatResponse.Fields {
		assert!(!Row.Semantic.trim().is_empty(), "{}", Row.Wire.As_Str());

		assert!(!Row.Unit.Text().trim().is_empty(), "{}", Row.Wire.As_Str());
	}
}

use super::super::Schema;
