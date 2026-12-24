//! # Route::Wind_RouteCatalog_Matches_Vine: Wind's R1-R43 route catalog

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Wind")
		.join("Source")
		.join("Configuration")
		.join("RouteCatalog")
		.join("Value")
		.join("RouteCatalog.ts");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Wind RouteCatalog/Value/RouteCatalog.ts");

	let Section = Text
		.split("const Value:")
		.nth(1)
		.expect("RouteCatalog table");

	let Body = Section.split("\n};").next().unwrap_or(Section);

	let mut IDs:Vec<String> = Vec::new();

	for Line in Body.lines() {
		let Trim = Line.trim();

		let Some((Key, _)) = Trim.split_once(": {") else {
			continue;
		};

		if Key.starts_with('R') && Key[1..].chars().all(|C| C.is_ascii_digit())
		{
			IDs.push(Key.to_string());
		}
	}

	IDs.sort();

	IDs.dedup();

	let mut Expected:Vec<String> =
		(1..=43).map(|Index| format!("R{Index}")).collect();

	Expected.sort();

	assert_eq!(IDs, Expected, "Wind RouteCatalog R1-R43");

	for ID in &IDs {
		assert!(
			Policy_By_Name(ID).is_some(),
			"Wind route {ID} missing from Vine ROUTES"
		);
	}
}

use Vine::Route::PolicyResolve::Policy_By_Name::Fn as Policy_By_Name;
