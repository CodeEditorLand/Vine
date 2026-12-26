//! # Vine::Boundary::Inspect::Row_Surfaces: generated RPC row reader
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: generated `Surface` names from `RPC.rs` handler
//!   rows, sorted.
//!
//! ## Limits
//!
//! - Text scan only; a line without a `Surface: "` prefix is ignored.

/// Generated `Surface` names from `RPC.rs` handler rows, sorted.
pub(in crate::Boundary) fn Fn(Text:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("Surface: \"") else {
			continue;
		};

		let Some(End) = Rest.find('"') else {
			continue;
		};

		Out.push(Rest[..End].to_string());
	}

	Out.sort();

	Out
}
