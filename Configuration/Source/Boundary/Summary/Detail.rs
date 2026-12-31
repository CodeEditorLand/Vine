//! # Vine::Boundary::Summary::Detail: one-line boundary counts
//!
//! ## Contract
//!
//! - `Fn(&BoundarySummaryRow) -> String`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

impl BoundarySummaryRow {
	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; generated files {} unmarked {}; \
			 generated rows {}; \
			 proto rpcs {} mismatches {}; plane {}",
			Common::Boundary::Detail_Prefix(
				self.Body.Files_Scanned,
				self.Body.Forbidden_Refs.len(),
				self.Body.Research_Files.len(),
				self.Body.Research_Deps.len(),
				self.Body.Local_Ledgers.len(),
				self.Body.Facades.len(),
			),
			self.Body.Generated_Files.len(),
			self.Body.Generated_Unmarked.len(),
			self.Body.Generated_Rows,
			self.Body.Proto_RPCs,
			self.Body.Proto_Mismatches.len(),
			self.Body.Plane_Declared,
		)
	}
}

use super::BoundarySummaryRow;
