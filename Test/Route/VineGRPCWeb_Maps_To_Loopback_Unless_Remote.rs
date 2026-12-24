//! # Route::VineGRPCWeb_Maps_To_Loopback_Unless_Remote: VineGRPCWeb policy mapping

#[test]
fn Fn() {
	let Case = |Shell:&str,

	            Workbench:&str,

	            ExtensionHost:&str,

	            Transport:&str|
	 -> Policy {
		Policy_Of(&Record {
			Route:"Custom".to_string(),

			Shell:Shell.to_string(),

			Workbench:Workbench.to_string(),

			ExtensionHost:ExtensionHost.to_string(),

			Transport:Transport.to_string(),

			Compile:Vec::new(),
		})
	};

	for (Shell, Workbench) in [
		("Tauri", "Static"),
		("Tauri", "Bundled"),
		("Tauri", "Sky"),
		("Browser", "Static"),
		("Browser", "Bundled"),
		("Browser", "Sky"),
	] {
		assert_eq!(
			Case(Shell, Workbench, "CocoonNode", "VineGRPCWeb"),
			Loopback_Policy,
			"{Shell}/{Workbench} VineGRPCWeb must map to Loopback"
		);
	}

	for Host in ["None", "WebWorker", "GroveWASM"] {
		assert_eq!(
			Case("Tauri", "Static", Host, "VineGRPCWeb"),
			Disabled_Policy,
			"VineGRPCWeb with ExtensionHost={Host} must map to Disabled"
		);
	}

	assert_eq!(
		Case("Tauri", "RemoteWeb", "ServerNode", "VineGRPCWeb"),
		Remote_Policy,
		"VineGRPCWeb under RemoteWeb must map to Remote"
	);

	assert_eq!(
		Case("Tauri", "Server", "ServerNode", "VineGRPCWeb"),
		Disabled_Policy,
		"VineGRPCWeb under Server must map to Disabled"
	);

	assert_eq!(Policy_By_Name("VineGRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("SkyVineGRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("BundledVineGRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("VineGRPC"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("WorkerVineGRPCWeb"), Some(Disabled_Policy));

	// The Vine policy enum keeps its four variants; VineGRPCWeb is a record
	// transport value, not a policy transport.
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Source =
		std::fs::read_to_string(Root.join("Configuration/Source/Route/Transport.rs"))
			.expect("read Vine Route/Transport.rs");

	let Policy_Enum = Source
		.split("pub enum Enum")
		.nth(1)
		.and_then(|Rest| Rest.split('}').next())
		.unwrap_or("");

	assert!(
		!Policy_Enum.contains("VineGRPCWeb"),
		"Vine policy enum must not add VineGRPCWeb"
	);
}

use Vine::Route::{
	Policy::{
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
		Struct as Policy,
	},
	PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Record::Struct as Record,
};
