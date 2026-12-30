//! # Route::Four_Way_Route_Parity: Vine/Cocoon/Mountain/Wind transport vocabulary

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	// Mountain: transport enum/validation and presets carry VinegRPCWeb.
	let Mountain_As_Str = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/Route/Dimension/Transport/As_Str.rs",
	))
	.expect("read Mountain Route/Dimension/Transport/As_Str.rs");

	assert!(
		Mountain_As_Str.contains("Enum::VinegRPCWeb => \"VinegRPCWeb\"")
			&& std::fs::read_to_string(Root.join(
				"../Mountain/Configuration/Source/Route/Resolution/Validate.rs"
			),)
			.expect("read Mountain Route/Resolution/Validate.rs")
			.contains("Transport::Enum::Enum::VinegRPCWeb"),

		"Mountain Transport enum must carry VinegRPCWeb"
	);

	let Mountain_Presets_Text = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/Domain/Route/Presets.rs"),
	)
	.expect("read Common Domain/Route/Presets.rs");

	let Mountain_Presets = Section(&Mountain_Presets_Text, "Const");

	for Name in [
		"VinegRPC",

		"VinegRPCWeb",

		"SkyVinegRPCWeb",

		"BundledVinegRPCWeb",

		"WorkerVinegRPCWeb",
	] {
		assert!(
			Mountain_Presets.contains(&format!("\"{Name}\"")),

			"Mountain PRESETS must carry {Name}"
		);
	}

	// Wind: TransportValue, ValidateRoute and SelectTransport carry both
	// Vine gRPC values.
	let Transport_Type = std::fs::read_to_string(Root.join(
		"../Wind/Source/Configuration/Route/Dimension/TransportValue.ts",
	))
	.expect("read Wind Route/Dimension/TransportValue.ts");

	assert!(
		Transport_Type.contains("\"VinegRPC\"")
			&& Transport_Type.contains("\"VinegRPCWeb\""),

		"Wind TransportValue must carry VinegRPC and VinegRPCWeb"
	);

	let Validate =
		std::fs::read_to_string(Root.join(
			"../Wind/Source/Configuration/Route/Validate/ValidateRoute.ts",
		))
		.expect("read Wind Route/Validate/ValidateRoute.ts");

	assert!(
		Validate.contains("VinegRPCWeb") && Validate.contains("VinegRPC"),

		"Wind ValidateRoute must validate VinegRPC and VinegRPCWeb"
	);

	let Select = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Plan/SelectTransport.ts"),
	)
	.expect("read Wind Route/Plan/SelectTransport.ts");

	assert!(
		Select.contains("VinegRPCWeb") && Select.contains("\"VinegRPC\""),

		"Wind SelectTransport must select VinegRPC and VinegRPCWeb"
	);

	// Cocoon: record parsing stays transport-generic, PolicyOf stays
	// transport-neutral and the preset/policy tables carry the new rows.
	let Cocoon_RouteFromEnv =
		std::fs::read_to_string(Root.join(
			"../Cocoon/Source/Configuration/Route/Function/RouteFromEnv.ts",
		))
		.expect("read Cocoon Route/Function/RouteFromEnv.ts");

	assert!(
		Cocoon_RouteFromEnv.contains("EnvValue(\"LandTransport\"")
			&& std::fs::read_to_string(Root.join(
				"../Cocoon/Source/Configuration/Route/Function/PolicyOf.ts"
			),)
			.expect("read Cocoon Route/Function/PolicyOf.ts")
			.contains("Record.Transport === \"Bridge\""),

		"Cocoon RouteFromEnv/PolicyOf must stay transport-generic"
	);

	let Cocoon_RoutePolicies =
		std::fs::read_to_string(Root.join(
			"../Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
		))
		.expect("read Cocoon Route/Value/RoutePolicies.ts");

	let Cocoon_MountainPresets =
		std::fs::read_to_string(Root.join(
			"../Cocoon/Source/Configuration/Route/Value/MountainPresets.ts",
		))
		.expect("read Cocoon Route/Value/MountainPresets.ts");

	for Name in [
		"VinegRPC",

		"VinegRPCWeb",

		"SkyVinegRPCWeb",

		"BundledVinegRPCWeb",

		"WorkerVinegRPCWeb",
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

use super::Section::Fn as Section;
