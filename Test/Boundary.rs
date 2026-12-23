//! # Vine::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Facades_Of_Reports_Pub_Use_Lines`: proves `pub use` lines are reported
//!   line-numbered.
//! - `Scan_Text_Ignores_Comments_And_Names_Code_Hits`: proves `//` comments are
//!   not facts and code hits are line-numbered.
//! - `Deps_Of_Reports_Only_Forbidden_Product_Dependencies`: proves the manifest
//!   scan reports forbidden crates in the three dependency sections and ignores
//!   product crates.
//! - `Current_Tree_Reports_Boundary_State`: proves the live Vine tree has no
//!   forbidden references, research files, forbidden dependencies, local
//!   ledgers or facades, the generated tree equals its `.Water_Emit.json`
//!   manifest with every file marked generated, `README.md` declares the
//!   Product plane, every generated `RPC.rs` handler row is a `ProductTile` in
//!   Water `RouteState.json`, no `ExtHostRPC/*` `ProductTile` is missing from
//!   the generated rows, the generated contract agrees (`RPC.rs` shape rows ↔
//!   `Water.proto` `rpc` entries, 0 mismatches), and `Passed()`/`Check()` are
//!   true.
//! - `Wave14_DebugLifecycle_Strips_Debug_Prefix`: `Server/Notification/
//!   DebugLifecycle.rs` validates the `debug.` prefix with `strip_prefix` and
//!   returns without emitting or fanning back when the prefix is absent.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (172 generated rows,
//!   172 shape-level `rpc` entries (per-method rpcs pruned) entries from
//!   `Protocol.json` `shapeMethods`; `ExtHostChatAgentsShape2`'s 22 methods are
//!   excluded because the shape is unobservable). Update `Proto_Rpcs` here when
//!   Water Emit's row/method set changes.
//! - Does not read the Water route partition or schema ledgers; only the switch
//!   ledger and the generated tree.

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

use Vine::Boundary::{Check, Report};

Common::Boundary_Helper_Tests!(Vine);

#[test]
fn Current_Tree_Reports_Boundary_State() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Water = Root.join("..").join("Water").join("Target");

	let Summary = Report(Root, &Water).expect("vine boundary report");

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert_eq!(
		Summary.Generated_Manifest,
		vec![
			"Module.rs".to_string(),
			"RPC.rs".to_string(),
			"Water.proto".to_string(),
		]
	);

	assert!(
		Summary.Generated_Missing.is_empty(),
		"{:?}",
		Summary.Generated_Missing
	);

	assert!(
		Summary.Generated_Untracked.is_empty(),
		"{:?}",
		Summary.Generated_Untracked
	);

	assert!(
		Summary.Generated_Unmarked.is_empty(),
		"{:?}",
		Summary.Generated_Unmarked
	);

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	assert_eq!(Summary.Generated_Rows, 172, "generated RPC handler rows");

	assert!(
		Summary.Unpromoted_Rows.is_empty(),
		"{:?}",
		Summary.Unpromoted_Rows
	);

	assert_eq!(Summary.Switch_ProductTiles, 402, "RouteState ProductTiles");

	assert!(
		Summary.Unemitted_ProductTiles.is_empty(),
		"{:?}",
		Summary.Unemitted_ProductTiles
	);

	assert_eq!(Summary.Proto_Rpcs, 172, "generated proto rpc entries");

	assert!(
		Summary.Proto_Mismatches.is_empty(),
		"{:?}",
		Summary.Proto_Mismatches
	);

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(
		Detail
			.contains("generated manifest 3 missing 0 untracked 0 unmarked 0"),
		"{Detail}"
	);

	assert!(
		Detail.contains(
			"generated rows 172 unpromoted 0; productTiles 402 unemitted 0"
		),
		"{Detail}"
	);

	assert!(Detail.contains("proto rpcs 172 mismatches 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(Check(Root, &Water).expect("vine boundary gate"), Detail);
}

#[test]
fn Wave14_DebugLifecycle_Strips_Debug_Prefix() {
	let Source = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Source/Server/Notification/DebugLifecycle.rs"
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
