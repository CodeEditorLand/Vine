//! # Vine::Boundary::Summary::Passed: is the boundary green?
//!
//! ## Contract
//!
//! - `Fn(&BoundarySummaryBody) -> bool`: true when every product-plane boundary condition holds.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

/// Whether every product-plane boundary condition holds.
pub fn Passed(Body:&BoundarySummaryBody) -> bool {

	Common::Boundary::Passed_Base(
		&Body.Forbidden_Refs,

		&Body.Research_Files,

		&Body.Research_Deps,

		&Body.Local_Ledgers,

		&Body.Facades,

		0,

		Body.Plane_Declared,
	) && !Body.Generated_Files.is_empty()

		&& Body.Generated_Unmarked.is_empty()

		&& Body.Generated_Rows > 0
		&& Body.Proto_RPCs > 0
		&& Body.Proto_Mismatches.is_empty()
}

use super::BoundarySummaryBody;
