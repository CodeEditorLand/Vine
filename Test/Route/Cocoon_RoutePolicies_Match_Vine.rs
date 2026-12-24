//! # Route::Cocoon_RoutePolicies_Match_Vine: Cocoon's route policy table

use super::Policy_Label::Fn as Policy_Label;
use Vine::Route::{
	Policy::{
		BridgePolicy::Const as Bridge_Policy,
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
	},
	Table::Routes::Const as ROUTES,
};

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Cocoon")
		.join("Source")
		.join("Configuration")
		.join("Route")
		.join("Value")
		.join("RoutePolicies.ts");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Cocoon Route/Value/RoutePolicies.ts");

	let Section = Text
		.split("const RoutePolicies")
		.nth(1)
		.expect("RoutePolicies table");

	let Body = Section.split("\n];").next().unwrap_or(Section);

	let mut Cocoon:Vec<(String, &str)> = Vec::new();

	for Line in Body.lines() {
		let Trim = Line.trim();

		if !Trim.starts_with("[\"") {
			continue;
		}

		let Some((_, After)) = Trim.split_once('"') else {
			continue;
		};

		let Some((Name, Rest)) = After.split_once('"') else {
			continue;
		};

		Cocoon.push((
			Name.to_string(),
			Policy_Label(
				&(match Rest
					.trim_start_matches(|C:char| C == ',' || C.is_whitespace())
					.trim_end_matches(|C:char| {
						C == ',' || C == ']' || C.is_whitespace()
					}) {
					"DisabledPolicy" => Disabled_Policy,

					"LoopbackPolicy" => Loopback_Policy,

					"BridgePolicy" => Bridge_Policy,

					"RemotePolicy" => Remote_Policy,

					Other => panic!("unknown Cocoon policy constant {Other}"),
				}),
			),
		));
	}

	Cocoon.sort();

	let mut Vine:Vec<(String, &str)> = ROUTES
		.iter()
		.map(|(Name, Policy)| (Name.to_string(), Policy_Label(Policy)))
		.collect();

	Vine.sort();

	assert_eq!(Cocoon.len(), 80, "Cocoon RoutePolicies rows");

	assert_eq!(Vine, Cocoon, "Cocoon/Vine route policy table");
}
