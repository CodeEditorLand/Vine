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
//!   Product plane, every generated `RPC.rs` handler row is a `ProductTile`
//!   in Water `RouteState.json`, the documented `ExtHostRPC/*` `ProductTile`
//!   set minus generated rows is `Unemitted_ProductTiles`, the generated
//!   contract agrees (`RPC.rs` shape rows ↔ `Water.proto` `rpc` entries, 1188
//!   entries, 0 mismatches), and `Passed()` is true iff no gap remains.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (171 generated rows,
//!   one unemitted ProductTile `ExtHostRPC/MainThreadChatAgentsShape2`, absent
//!   from Water `Map/Mountain.json`) and flips to `Passed()` automatically
//!   once Water Emit emits that row; Vine never hand-adds it.
//! - Does not read the Water route partition; only the switch ledger.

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

use Vine::Boundary::{Check, Deps_Of, Facades_Of, Report, Scan_Text};

#[test]
fn Facades_Of_Reports_Pub_Use_Lines() {
	let Text = "pub use crate::X;\n\tpub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

	let Hits = Facades_Of(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0].0, 1);

	assert_eq!(Hits[1].0, 2);
}

#[test]
fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
	let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.rs\";\n";

	let Hits = Scan_Text(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0], (2, "Schema.json"));

	assert_eq!(Hits[1], (3, "Keys.json"));
}

#[test]
fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
	let Manifest = "[package]\nname = \"Vine\"\n\n[dependencies]\nWater = { workspace = true }\nVine = { workspace = true }\n\n[build-dependencies]\nHarness = \"1\"\n\n[dev-dependencies]\nDriver = \"1\"\n";

	let Deps = Deps_Of(Manifest);

	assert_eq!(
		Deps,
		vec![
			"[dependencies]:Water".to_string(),
			"[build-dependencies]:Harness".to_string(),
			"[dev-dependencies]:Driver".to_string(),
		]
	);
}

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

	assert!(Summary.Generated_Missing.is_empty(), "{:?}", Summary.Generated_Missing);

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

	assert_eq!(Summary.Generated_Rows, 171, "generated RPC handler rows");

	assert!(Summary.Unpromoted_Rows.is_empty(), "{:?}", Summary.Unpromoted_Rows);

	assert_eq!(Summary.Switch_ProductTiles, 402, "RouteState ProductTiles");

	assert_eq!(
		Summary.Unemitted_ProductTiles,
		vec!["ExtHostRPC/MainThreadChatAgentsShape2".to_string()],
		"unemitted ExtHostRPC ProductTiles"
	);

	assert_eq!(Summary.Proto_Rpcs, 1188, "generated proto rpc entries");

	assert!(
		Summary.Proto_Mismatches.is_empty(),
		"{:?}",
		Summary.Proto_Mismatches
	);

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(
		Detail.contains("generated manifest 3 missing 0 untracked 0 unmarked 0"),
		"{Detail}"
	);

	assert!(
		Detail.contains("generated rows 171 unpromoted 0; productTiles 402 unemitted 1"),
		"{Detail}"
	);

	assert!(Detail.contains("proto rpcs 1188 mismatches 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");

	let Passed = Summary.Generated_Rows > 0
		&& Summary.Unpromoted_Rows.is_empty()
		&& Summary.Unemitted_ProductTiles.is_empty()
		&& Summary.Proto_Rpcs > 0
		&& Summary.Proto_Mismatches.is_empty()
		&& Summary.Facades.is_empty()
		&& Summary.Plane_Declared;

	assert_eq!(Summary.Passed(), Passed, "{Detail}");

	if Passed {
		assert!(Check(Root, &Water).is_ok(), "{Detail}");
	} else {
		let Refusal = Check(Root, &Water).expect_err("vine boundary refuses");

		assert!(Refusal.contains("vine_boundary refused"), "{Refusal}");
	}
}
