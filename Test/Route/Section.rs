//! # Route::Section: extracts one `pub const` table body

/// The text of one `pub const <Name>... = [...];` table in a Rust source.
pub(super) fn Fn(Text:&str, Name:&str) -> String {

	let Needle = format!("pub const {Name}");

	let Some((_, Rest)) = Text.split_once(&Needle) else {
		return String::new();
	};

	Rest.split_once("\n];")
		.map(|(Body, _)| Body.to_string())
		.unwrap_or_default()
}
