//! # Route::VinegRPCWeb_Maps_To_Loopback_Unless_Remote: VinegRPCWeb policy mapping

#[test]
fn Fn() {
	let Case = |Shell: &str,

	            Workbench: &str,

	            ExtensionHost: &str,

	            Transport: &str|
	 -> Policy {
		Policy_Of(&Record::From_Body(
			"Custom".to_string(),
			RecordBody {
				Route: "Custom".to_string(),

				Shell: Shell.to_string(),

				Workbench: Workbench.to_string(),

				ExtensionHost: ExtensionHost.to_string(),

				Transport: Transport.to_string(),

				Compile: Vec::new(),
			},
		))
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
			Case(Shell, Workbench, "CocoonNode", "VinegRPCWeb"),
			Loopback_Policy,
			"{Shell}/{Workbench} VinegRPCWeb must map to Loopback"
		);
	}

	for Host in ["None", "WebWorker", "GroveWASM"] {
		assert_eq!(
			Case("Tauri", "Static", Host, "VinegRPCWeb"),
			Disabled_Policy,
			"VinegRPCWeb with ExtensionHost={Host} must map to Disabled"
		);
	}

	assert_eq!(
		Case("Tauri", "RemoteWeb", "ServerNode", "VinegRPCWeb"),
		Remote_Policy,
		"VinegRPCWeb under RemoteWeb must map to Remote"
	);

	assert_eq!(
		Case("Tauri", "Server", "ServerNode", "VinegRPCWeb"),
		Disabled_Policy,
		"VinegRPCWeb under Server must map to Disabled"
	);

	assert_eq!(Policy_By_Name("VinegRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("SkyVinegRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("BundledVinegRPCWeb"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("VinegRPC"), Some(Loopback_Policy));

	assert_eq!(Policy_By_Name("WorkerVinegRPCWeb"), Some(Disabled_Policy));

	// The Vine policy enum keeps its four variants; VinegRPCWeb is a record
	// transport value, not a policy transport.
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	assert!(
		!std::fs::read_to_string(
			Root.join("Configuration/Source/Route/Transport.rs")
		)
		.expect("read Vine Route/Transport.rs")
		.split("pub enum Enum")
		.nth(1)
		.and_then(|Rest| Rest.split('}').next())
		.unwrap_or("")
		.contains("VinegRPCWeb"),
		"Vine policy enum must not add VinegRPCWeb"
	);
}

use Vine::Route::{
	Security::Policy::{
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
		RoutePolicy as Policy,
	},
	Security::PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Environment::Record::{RouteRecordBody as RecordBody, RouteRecordRow as Record},
};
