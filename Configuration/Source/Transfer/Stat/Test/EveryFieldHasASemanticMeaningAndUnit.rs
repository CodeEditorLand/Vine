//! # Vine::Transfer::Stat::Test::EveryFieldHasASemanticMeaningAndUnit: every recorded field carries a non-empty semantic meaning and unit

/// Every recorded field carries a non-empty semantic meaning and unit.
#[test]
fn Fn() {

	for Item in Field::Const::Const {
		assert!(!Item.Semantic.is_empty(), "{}", Item.Wire);

		assert!(!Item.Unit.is_empty(), "{}", Item.Wire);
	}
}

use super::super::Field;
