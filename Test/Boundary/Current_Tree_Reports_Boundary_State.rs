//! # Boundary::Current_Tree_Reports_Boundary_State

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary = Report::Fn(Root).expect("vine boundary report");

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert_eq!(
		Summary.Generated_Files,

		vec![
			"Module.rs".to_string(),

			"RPC.rs".to_string(),

			"Protocol.proto".to_string(),
		]
	);

	assert!(
		Summary.Generated_Unmarked.is_empty(),

		"{:?}",

		Summary.Generated_Unmarked
	);

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	assert_eq!(Summary.Generated_Rows, 172, "generated RPC handler rows");

	assert_eq!(Summary.Proto_RPCs, 172, "generated proto rpc entries");

	assert!(
		Summary.Proto_Mismatches.is_empty(),

		"{:?}",

		Summary.Proto_Mismatches
	);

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
