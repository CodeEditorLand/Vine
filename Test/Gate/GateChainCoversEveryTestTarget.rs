//! # Gate::GateChainCoversEveryTestTarget

#[test]
fn Fn() {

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

	assert!(Script.contains("--features Protocol_Generated"));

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

use std::path::Path;

use super::Manifest_Test_Names::Fn as Manifest_Test_Names;
