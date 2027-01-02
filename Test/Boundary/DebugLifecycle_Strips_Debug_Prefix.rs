//! # Boundary::DebugLifecycle_Strips_Debug_Prefix: debug lifecycle strips debug prefix

#[test]
fn Fn() {
	let Source = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Server/Notification/Misc/DebugLifecycle.rs"
	))
	.expect("read DebugLifecycle.rs");

	for Marker in [
		"let Some(Suffix) = MethodName.strip_prefix(\"debug.\") else {",
		"return;",
		"Host.EmitToRenderer(",
		"&format!(\"sky://debug/{}\", Suffix),",
		"\"$onDidChangeBreakpoints\"",
		"\"added\": Added",
		"\"changed\": []",
		"\"removed\": Removed",
	] {
		assert!(
			Source.contains(Marker),
			"DebugLifecycle.rs: missing source marker {Marker:?}"
		);
	}

	assert!(
		!Source.contains("MethodName[6..]"),
		"DebugLifecycle.rs must not slice at a fixed prefix offset"
	);
}
