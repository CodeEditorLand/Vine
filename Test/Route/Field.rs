//! # Route::Field: extracts one field from a generated `Row { ... }` block

/// Extracts `Name: "Value"` from one generated `Row { ... }` block.
pub(super) fn Fn(Block:&str, Name:&str) -> String {

	let Needle = format!("{Name}: \"");

	let Some(Rest) = Block.split_once(&Needle).map(|(_, Rest)| Rest) else {
		return String::new();
	};

	Rest.split_once('"').map(|(Value, _)| Value.to_string()).unwrap_or_default()
}
