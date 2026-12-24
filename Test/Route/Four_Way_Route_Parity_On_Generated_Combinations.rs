//! # Route::Four_Way_Route_Parity_On_Generated_Combinations: Vine/Cocoon/Mountain/Wind parity

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Generated =
		Root.join("../Mountain/Configuration/Generated/Water/Route.rs");

	let Text = std::fs::read_to_string(&Generated)
		.expect("read Mountain Generated/Water/Route.rs");

	let Blocks:Vec<&str> = Text
		.split("\n    Row {")
		.skip(1)
		.map(|Block| Block.split("},").next().unwrap_or(Block))
		.collect();

	let mut Combinations = 0usize;

	let mut Web = 0usize;

	for Block in Blocks {
		if Field(Block, "Kind") != "Combination" {
			continue;
		}

		Combinations += 1;

		let Shell = Field(Block, "Shell");

		let Workbench = Field(Block, "Workbench");

		let ExtensionHost = Field(Block, "ExtensionHost");

		let Transport = Field(Block, "Transport");

		let Record = Record {
			Route:"Combination".to_string(),

			Shell:Shell.clone(),

			Workbench:Workbench.clone(),

			ExtensionHost:ExtensionHost.clone(),

			Transport:Transport.clone(),

			Compile:Vec::new(),
		};

		assert_eq!(
			Policy_Of(&Record),
			Expected_From_Dims(&Workbench, &ExtensionHost),
			"Vine policy for generated combination {}",
			Field(Block, "ID")
		);

		if Transport == "VineGRPCWeb" {
			Web += 1;
		}
	}

	assert_eq!(Combinations, 120, "generated valid combinations");

	assert_eq!(Web, 24, "generated VineGRPCWeb combinations");

	// Mountain: transport enum/validation and presets carry VineGRPCWeb.
	let Mountain_As_Str = std::fs::read_to_string(
		Root.join("../Mountain/Configuration/Source/Route/Dimension/Transport/As_Str.rs"),
	)
	.expect("read Mountain Route/Dimension/Transport/As_Str.rs");

	let Mountain_Validate = std::fs::read_to_string(
		Root.join("../Mountain/Configuration/Source/Route/Resolution/Validate.rs"),
	)
	.expect("read Mountain Route/Resolution/Validate.rs");

	assert!(
		Mountain_As_Str.contains("Enum::VineGRPCWeb => \"VineGRPCWeb\"")
			&& Mountain_Validate.contains("Transport::Enum::Enum::VineGRPCWeb"),
		"Mountain Transport enum must carry VineGRPCWeb"
	);

	let Mountain_Presets_Text = std::fs::read_to_string(
		Root.join("../Mountain/Configuration/Source/Route/Table/Presets.rs"),
	)
	.expect("read Mountain Route/Table/Presets.rs");

	let Mountain_Presets = Section(&Mountain_Presets_Text, "Const");

	for Name in [
		"VineGRPC",
		"VineGRPCWeb",
		"SkyVineGRPCWeb",
		"BundledVineGRPCWeb",
		"WorkerVineGRPCWeb",
	] {
		assert!(
			Mountain_Presets.contains(&format!("\"{Name}\"")),
			"Mountain PRESETS must carry {Name}"
		);
	}

	// Wind: TransportValue, ValidateRoute and SelectTransport carry both
	// Vine gRPC values.
	let Transport_Type = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Dimension/TransportValue.ts"),
	)
	.expect("read Wind Route/Dimension/TransportValue.ts");

	assert!(
		Transport_Type.contains("\"VineGRPC\"")
			&& Transport_Type.contains("\"VineGRPCWeb\""),
		"Wind TransportValue must carry VineGRPC and VineGRPCWeb"
	);

	let Validate = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Validate/ValidateRoute.ts"),
	)
	.expect("read Wind Route/Validate/ValidateRoute.ts");

	assert!(
		Validate.contains("VineGRPCWeb") && Validate.contains("VineGRPC"),
		"Wind ValidateRoute must validate VineGRPC and VineGRPCWeb"
	);

	let Select = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Plan/SelectTransport.ts"),
	)
	.expect("read Wind Route/Plan/SelectTransport.ts");

	assert!(
		Select.contains("VineGRPCWeb") && Select.contains("\"VineGRPC\""),
		"Wind SelectTransport must select VineGRPC and VineGRPCWeb"
	);

	// Cocoon: record parsing stays transport-generic, PolicyOf stays
	// transport-neutral and the preset/policy tables carry the new rows.
	let Cocoon_RouteFromEnv = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Function/RouteFromEnv.ts"),
	)
	.expect("read Cocoon Route/Function/RouteFromEnv.ts");

	let Cocoon_PolicyOf = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Function/PolicyOf.ts"),
	)
	.expect("read Cocoon Route/Function/PolicyOf.ts");

	assert!(
		Cocoon_RouteFromEnv.contains("EnvValue(\"LandTransport\"")
			&& Cocoon_PolicyOf.contains("Record.Transport === \"Bridge\""),
		"Cocoon RouteFromEnv/PolicyOf must stay transport-generic"
	);

	let Cocoon_RoutePolicies = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts"),
	)
	.expect("read Cocoon Route/Value/RoutePolicies.ts");

	let Cocoon_MountainPresets = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Value/MountainPresets.ts"),
	)
	.expect("read Cocoon Route/Value/MountainPresets.ts");

	for Name in [
		"VineGRPC",
		"VineGRPCWeb",
		"SkyVineGRPCWeb",
		"BundledVineGRPCWeb",
		"WorkerVineGRPCWeb",
	] {
		assert!(
			Cocoon_RoutePolicies.contains(&format!("[\"{Name}\", ")),
			"Cocoon RoutePolicies must carry {Name}"
		);

		assert!(
			Cocoon_MountainPresets.contains(&format!("Name: \"{Name}\"")),
			"Cocoon MountainPresets must carry {Name}"
		);
	}
}

use super::Expected_From_Dims::Fn as Expected_From_Dims;
use super::Field::Fn as Field;
use super::Section::Fn as Section;
use Vine::Route::{
	PolicyResolve::Policy_Of::Fn as Policy_Of,
	Record::Struct as Record,
};
