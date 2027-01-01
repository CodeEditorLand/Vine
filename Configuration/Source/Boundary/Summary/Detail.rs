//! # Vine::Boundary::Summary::Detail: one-line boundary counts
//!
//! ## Contract
//!
//! - `Fn(&BoundarySummaryBody) -> String`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

/// Deterministic one-line detail with every count.
pub fn Detail(Body:&BoundarySummaryBody) -> String {

	format!(
		"{}; generated files {} unmarked {}; generated rows {}; proto rpcs {} mismatches {}; plane {}",

		Common::Boundary::Detail_Prefix(
			Body.Files_Scanned,

			Body.Forbidden_Refs.len(),

			Body.Research_Files.len(),

			Body.Research_Deps.len(),

			Body.Local_Ledgers.len(),

			Body.Facades.len(),
		),

		Body.Generated_Files.len(),

		Body.Generated_Unmarked.len(),

		Body.Generated_Rows,

		Body.Proto_RPCs,

		Body.Proto_Mismatches.len(),

		Body.Plane_Declared,
	)
}

use super::BoundarySummaryBody;
