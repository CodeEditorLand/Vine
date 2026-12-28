//! # Vine::Boundary::Summary::Passed: is the boundary green?
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool`: true when every product-plane boundary condition
//!   holds.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

impl Struct {

	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		Common::Boundary::Passed_Base(
			&self.Forbidden_Refs,

			&self.Research_Files,

			&self.Research_Deps,

			&self.Local_Ledgers,

			&self.Facades,

			0,

			self.Plane_Declared,
		) && !self.Generated_Manifest.is_empty()

			&& self.Generated_Missing.is_empty()

			&& self.Generated_Untracked.is_empty()

			&& self.Generated_Unmarked.is_empty()

			&& self.Generated_Rows > 0
			&& self.Unpromoted_Rows.is_empty()

			&& self.Unemitted_ProductTiles.is_empty()

			&& self.Proto_RPCs > 0
			&& self.Proto_Mismatches.is_empty()
	}
}

use super::Struct;
