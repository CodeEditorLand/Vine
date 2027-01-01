//! # Vine::Boundary::Inspect::Proto_RPCs: generated proto rpc reader
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: `rpc` method names from the generated
//!   `Configuration/Generated/Protocol.proto`, sorted.
//!
//! ## Limits
//!
//! - Text scan only; a line without an `rpc ` prefix is ignored.

/// `rpc` method names from the generated `Protocol.proto`, sorted.
pub(in crate::Boundary) fn Fn(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("rpc ") else {
			continue;
		};

		let Some(End) = Rest.find('(') else {
			continue;
		};

		Out.push(Rest[..End].trim().to_string());
	}

	Out.sort();

	Out
}
