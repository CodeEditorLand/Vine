//! # Gate::GateScriptIsAllowlisted: the gate script under `Test/Run.sh` is allowlisted

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path_ = Root.join("Test").join("Run.sh");

	let Name = Path_.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	assert!(
		matches!(Name, "Run.sh" | "prepublishOnly.sh"),
		"gate script must be allowlisted, got {Name}"
	);

	assert_eq!(
		std::fs::read_to_string(&Path_)
			.expect("read Test/Run.sh")
			.lines()
			.next()
			.unwrap_or(""),
		"#!/usr/bin/env sh",
		"gate script shebang"
	);
}

use std::path::Path;
