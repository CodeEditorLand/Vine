//! # Vine::Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(VineRoot, WaterDir) -> Result<String, String>`: hard gate; returns the
//!   exact counts when green, refuses otherwise.
//!
//! ## Limits
//!
//! - Reads `Report::Fn`; does not rescan independently.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report::Fn` error or the refusal detail with every count.
pub fn Fn(VineRoot:&Path, WaterDir:&Path) -> Result<String, String> {

	let Summary = Report::Fn(VineRoot, WaterDir)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("vine_boundary refused: {}", Summary.Detail()))
	}
}

use std::path::Path;

use super::Report;
