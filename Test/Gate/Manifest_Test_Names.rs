//! # Gate::Manifest_Test_Names: extracts `[[test]]` names from a manifest

/// Reads the `name` of every `[[test]]` entry in a Cargo manifest.
pub(super) fn Fn(Manifest:&str) -> Vec<String> {

	let mut Names = Vec::new();

	let mut In_Test = false;

	for Line in Manifest.lines() {
		let Trim = Line.trim();

		if Trim.starts_with('[') {
			In_Test = Trim == "[[test]]";

			continue;
		}

		if !In_Test {
			continue;
		}

		if let Some(Rest) = Trim.strip_prefix("name") {
			if let Some((_, Value)) = Rest.split_once('=') {
				let Name = Value.trim().trim_matches('"').to_string();

				if !Name.is_empty() {
					Names.push(Name);
				}
			}
		}
	}

	Names
}
