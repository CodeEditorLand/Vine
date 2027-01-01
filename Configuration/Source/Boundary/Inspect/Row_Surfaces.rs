//! # Vine::Boundary::Inspect::Row_Surfaces: generated RPC row reader
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: generated `Surface` names decoded from the
//!   compact `RPC.rs` handler string pool and packed `HANDLER_SURFACE` column,
//!   sorted.
//!
//! ## Limits
//!
//! - Text scan only; relies on the generated `STRINGS` pool and
//!   `HANDLER_SURFACE` column layout.

/// Generated `Surface` names from `RPC.rs` handler rows, sorted.
pub(in crate::Boundary) fn Fn(Text: &str) -> Vec<String> {
	let Strings = Read_Pool(Text);

	let Indices = Read_Column(Text, "HANDLER_SURFACE");

	let mut Out: Vec<String> = Indices
		.into_iter()
		.filter_map(|Index| Strings.get(Index).cloned())
		.collect();

	Out.sort();

	Out
}

/// The quoted strings of the generated shared pool.
fn Read_Pool(Text: &str) -> Vec<String> {
	let Some(Start) = Text.find("const STRINGS: &[&'static str] = &[") else {
		return Vec::new();
	};

	let Rest = &Text[Start..];

	let Some(End) = Rest.find("\n];") else {
		return Vec::new();
	};

	Rest[..End]
		.lines()
		.skip(1)
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.filter_map(|Line| {
			let Value = Line.strip_suffix(',')?.trim();

			let Value = Value.strip_prefix('"')?.strip_suffix('"')?;

			Some(Value.to_string())
		})
		.collect()
}

/// The packed `u16` indices of one generated column.
fn Read_Column(Text: &str, Name: &str) -> Vec<usize> {
	let Marker = format!("const {Name}: &[u16] = &[");

	let Some(Start) = Text.find(&Marker) else {
		return Vec::new();
	};

	let Rest = &Text[Start + Marker.len()..];

	let Some(End) = Rest.find("];") else {
		return Vec::new();
	};

	Rest[..End]
		.split(|Character: char| !Character.is_ascii_digit())
		.filter(|Part| !Part.is_empty())
		.filter_map(|Part| Part.parse::<usize>().ok())
		.collect()
}
