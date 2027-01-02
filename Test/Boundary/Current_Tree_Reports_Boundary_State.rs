//! # Boundary::Current_Tree_Reports_Boundary_State: the current tree's boundary report is clean and validates

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary = Report::Fn(Root).expect("vine boundary report");

	assert!(
		Summary.Body.Forbidden_Refs.is_empty(),
		"{:?}",
		Summary.Body.Forbidden_Refs
	);

	assert!(
		Summary.Body.Research_Files.is_empty(),
		"{:?}",
		Summary.Body.Research_Files
	);

	assert!(
		Summary.Body.Research_Deps.is_empty(),
		"{:?}",
		Summary.Body.Research_Deps
	);

	assert!(
		Summary.Body.Local_Ledgers.is_empty(),
		"{:?}",
		Summary.Body.Local_Ledgers
	);

	assert!(Summary.Body.Facades.is_empty(), "{:?}", Summary.Body.Facades);

	assert_eq!(
		Summary.Body.Generated_Files,
		vec![
			"Module.rs".to_string(),
			"Protocol.proto".to_string(),
			"RPC.rs".to_string(),
		]
	);

	assert!(
		Summary.Body.Generated_Unmarked.is_empty(),
		"{:?}",
		Summary.Body.Generated_Unmarked
	);

	assert!(
		Summary.Body.Plane_Declared,
		"README must declare the Product plane"
	);

	assert_eq!(Summary.Body.Generated_Rows, 172, "generated RPC handler rows");

	assert_eq!(Summary.Body.Proto_RPCs, 172, "generated proto rpc entries");

	assert!(
		Summary.Body.Proto_Mismatches.is_empty(),
		"{:?}",
		Summary.Body.Proto_Mismatches
	);

	assert!(Summary.Validate().is_ok());

	assert_eq!(Summary.NoticeID, "Vine.BoundarySummary");

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(Detail.contains("generated files 3 unmarked 0"), "{Detail}");

	assert!(Detail.contains("generated rows 172"), "{Detail}");

	assert!(Detail.contains("proto rpcs 172 mismatches 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(Check::Fn(Root).expect("vine boundary gate"), Detail);
}

use std::path::Path;

use Vine::Boundary::{Check, Report};
