//! # Vine::Boundary::Summary::Detail: one-line boundary counts
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

impl Struct {

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; generated manifest {} missing {} untracked {} unmarked {}; \
			 generated rows {} unpromoted {}; productTiles {} unemitted {}; \
			 proto rpcs {} mismatches {}; plane {}",
			Common::Boundary::Detail_Prefix(
				self.Files_Scanned,

				self.Forbidden_Refs.len(),

				self.Research_Files.len(),

				self.Research_Deps.len(),

				self.Local_Ledgers.len(),

				self.Facades.len(),
			),

			self.Generated_Manifest.len(),

			self.Generated_Missing.len(),

			self.Generated_Untracked.len(),

			self.Generated_Unmarked.len(),

			self.Generated_Rows,

			self.Unpromoted_Rows.len(),

			self.Switch_ProductTiles,

			self.Unemitted_ProductTiles.len(),

			self.Proto_RPCs,

			self.Proto_Mismatches.len(),

			self.Plane_Declared,
		)
	}
}

use super::Struct;
