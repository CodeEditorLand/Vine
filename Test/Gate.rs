//! # Vine::Test::Gate: gate-chain structure test
//!
//! ## Contract
//!
//! - `GateChainCoversEveryTestTarget`: reads `Cargo.toml` `[[test]]` entries and
//!   asserts `Test/Run.sh` runs `--test <Name>` for every one of them (plus
//!   `--features Water_Generated`, the multiplexer feature library tests,
//!   `--lib`, `cargo check -p Vine --offline` and the `--all-features` build),
//!   so a new test target or feature surface cannot silently escape the chain.
//! - `GateScriptIsAllowlisted`: asserts the chain script is named `Run.sh`
//!   (the repository `ShellAllowlist` only allows `Run.sh` and
//!   `prepublishOnly.sh`) and starts with `#!/usr/bin/env bash`.
//!
//! ## Limits
//!
//! - Does not execute the chain: it is a structural check; `bash Test/Run.sh`
//!   runs the targets, library tests and build.
//! - Reads the script and manifest as text; a reformat that still names every
//!   target keeps passing.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

fn Manifest_Test_Names(Manifest:&str) -> Vec<String> {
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

#[test]
fn GateChainCoversEveryTestTarget() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Manifest = std::fs::read_to_string(Root.join("Cargo.toml"))
		.expect("read Cargo.toml");

	let Script = std::fs::read_to_string(Root.join("Test").join("Run.sh"))
		.expect("read Test/Run.sh");

	let Names = Manifest_Test_Names(&Manifest);

	assert!(
		Names.len() >= 8,
		"expected the gate and feature test targets, got {Names:?}"
	);

	for Name in &Names {
		assert!(
			Script.contains(&format!("--test {Name}")),
			"Test/Run.sh must run --test {Name}"
		);
	}

	assert!(Script.contains("--features Water_Generated"));

	assert!(Script.contains("--lib"));

	assert!(
		Script.contains("--no-default-features --features multiplexer --lib"),
		"Test/Run.sh must run the multiplexer feature library tests"
	);

	assert!(Script.contains("cargo check -p Vine --offline"));

	assert!(
		Script.contains("--all-features"),
		"Test/Run.sh must check the all-features build"
	);
}

#[test]
fn GateScriptIsAllowlisted() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path_ = Root.join("Test").join("Run.sh");

	let Name = Path_
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	assert!(
		matches!(Name, "Run.sh" | "prepublishOnly.sh"),
		"gate script must be allowlisted, got {Name}"
	);

	let Text = std::fs::read_to_string(&Path_).expect("read Test/Run.sh");

	assert_eq!(
		Text.lines().next().unwrap_or(""),
		"#!/usr/bin/env bash",
		"gate script shebang"
	);
}
