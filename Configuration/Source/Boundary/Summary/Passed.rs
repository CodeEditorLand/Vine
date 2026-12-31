//! # Vine::Boundary::Summary::Passed: is the boundary green?
//!
//! ## Contract
//!
//! - `Fn(&BoundarySummaryRow) -> bool`: true when every product-plane boundary condition
//!   holds.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

impl BoundarySummaryRow {
	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		Common::Boundary::Passed_Base(
			&self.Body.Forbidden_Refs,
			&self.Body.Research_Files,
			&self.Body.Research_Deps,
			&self.Body.Local_Ledgers,
			&self.Body.Facades,
			0,
			self.Body.Plane_Declared,
		) && !self.Body.Generated_Files.is_empty()
			&& self.Body.Generated_Unmarked.is_empty()
			&& self.Body.Generated_Rows > 0
			&& self.Body.Proto_RPCs > 0
			&& self.Body.Proto_Mismatches.is_empty()
	}
}

use super::BoundarySummaryRow;
