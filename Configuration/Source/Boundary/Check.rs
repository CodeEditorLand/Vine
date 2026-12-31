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
pub fn Fn(VineRoot:&Path) -> Result<String, String> {
	let Summary = Report::Fn(VineRoot)?;

	if Summary::Passed(&Summary.Body) {
		Ok(Summary::Detail(&Summary.Body))
	} else {
		Err(format!("vine_boundary refused: {}", Summary::Detail(&Summary.Body)))
	}
}

use std::path::Path;

use super::{Report, Summary::{Passed, Detail}};