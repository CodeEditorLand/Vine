//! # Boundary::Current_Tree_Reports_Boundary_State

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Water = Root.join("..").join("Water").join("Target");

	let Summary = Report::Fn(Root, &Water).expect("vine boundary report");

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

	assert_eq!(Summary.Proto_RPCs, 172, "generated proto rpc entries");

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

	assert_eq!(Check::Fn(Root, &Water).expect("vine boundary gate"), Detail);
}

use std::path::Path;

use Vine::Boundary::{Check, Report};
