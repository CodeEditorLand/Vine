//! # Vine::Boundary::Inspect::Manifest_Files: generated-manifest reader
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Vec<String>, String>`: reads
//!   `Configuration/Generated/.Water_Emit.json` into its sorted file list.
//!
//! ## Limits
//!
//! - Returns an error when the manifest is unreadable, malformed, or lacks a
//!   `files` array.

/// Reads `Configuration/Generated/.Water_Emit.json` into its sorted file list.
pub(in crate::Boundary) fn Fn(Path:&Path) -> Result<Vec<String>, String> {

	let Text = std::fs::read_to_string(Path)
		.map_err(|Error| format!("boundary: {}: {Error}", Path.display()))?;

	let Value:serde_json::Value = serde_json::from_str(&Text)
		.map_err(|Error| format!("boundary: {}: {Error}", Path.display()))?;

	let Files =
		Value.get("files").and_then(serde_json::Value::as_array).ok_or_else(
			|| format!("boundary: {}: missing files array", Path.display()),
		)?;

	let mut Out:Vec<String> = Files
		.iter()
		.filter_map(|Item| Item.as_str().map(str::to_string))
		.collect();

	Out.sort();

	Ok(Out)
}

use std::path::Path;
