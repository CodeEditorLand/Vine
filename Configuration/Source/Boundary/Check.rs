//! # Vine::Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(VineRoot) -> Result<String, String>`: hard gate; returns the exact
//!   counts when green, refuses otherwise.
//!
//! ## Limits
//!
//! - Reads `Report::Fn`; does not rescan independently.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report::Fn` error or the refusal detail with every count.
pub fn Fn(VineRoot: &Path) -> Result<String, String> {
	let ReportSummary = Report::Fn(VineRoot)?;

	if Summary::Passed::Passed(&ReportSummary.Body) {
		Ok(Summary::Detail::Detail(&ReportSummary.Body))
	} else {
		Err(format!(
			"vine_boundary refused: {}",
			Summary::Detail::Detail(&ReportSummary.Body)
		))
	}
}

use std::path::Path;

use super::{Report, Summary};
