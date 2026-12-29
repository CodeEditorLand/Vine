//! # Vine::Boundary::Inspect::Manifest_Files: typed emitted-file state reader
//!
//! ## Contract
//!
//! - `Fn(Store_Path:&Path, Tree:&str) -> Result<Vec<String>, String>`: reads
//!   the `Store::Derived::Kind::WaterEmitState` rows of one generated tree from
//!   `Store_Path` into its sorted `File` list; a missing or unreadable store is
//!   refused.
//!
//! ## Limits
//!
//! - Returns an error when the store is absent/unreadable or a row is
//!   malformed; a kind with no rows for the tree yields an empty list.

/// Reads the typed emitted-file state of one generated tree into its sorted
/// file list.
pub(in crate::Boundary) fn Fn(
	Store_Path:&Path,

	Tree:&str,
) -> Result<Vec<String>, String> {
	let Rows = Store::Derived::Read::Fn(
		Store_Path,
		Store::Derived::Kind::Enum::WaterEmitState,
	)
	.map_err(|Cause| format!("boundary: {}: {Cause}", Store_Path.display()))?;

	let mut Out:Vec<String> = Rows
		.iter()
		.filter_map(|Row| {
			if Text_Of(Row, "Tree").as_deref() != Some(Tree) {
				return None;
			}

			Text_Of(Row, "File")
		})
		.collect();

	Out.sort();

	Ok(Out)
}

fn Text_Of(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

			_ => None,
		}
	})
}

use std::path::Path;
