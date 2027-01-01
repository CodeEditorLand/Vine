//! # Vine::Boundary::Inspect::Marked_Generated: generated-marker check
//!
//! ## Contract
//!
//! - `Fn(Text) -> bool`: whether `Text` carries one of the generated-file
//!   markers.
//!
//! ## Limits
//!
//! - Matches by substring anywhere in the file.

/// Whether `Text` carries one of the generated-file markers.
pub(in crate::Boundary) fn Fn(Text: &str) -> bool {
	GENERATED_MARKERS.iter().any(|Marker| Text.contains(*Marker))
}

use super::super::Rule::GeneratedMarkers::Const as GENERATED_MARKERS;
