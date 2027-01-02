//! # Route::Server_Routes_Disable_Vine: server routes disable Vine gRPC

#[test]
fn Fn() {
	for Name in [
		"Server",
		"Static",
		"Worker",
		"WebWorker",
		"GroveWASM",
		"R1",
		"R2",
		"R4",
		"R10",
		"R11",
		"R15",
		"R17",
		"R18",
		"R19",
		"R34",
		"R43",
		"R50",
	] {
		assert_eq!(Policy_By_Name(Name), Some(Disabled_Policy), "route {Name}");
	}

	for Name in ["R44", "R45", "R46", "R47", "R48", "R49"] {
		assert_eq!(Policy_By_Name(Name), Some(Loopback_Policy), "route {Name}");
	}

	assert_eq!(
		Policy_Of(&Record::From_Body(
			"Custom".to_string(),
			RecordBody {
				Route: "Custom".to_string(),

				Shell: "Tauri".to_string(),

				Workbench: "Server".to_string(),

				ExtensionHost: "ServerNode".to_string(),

				Transport: "ServerWS".to_string(),

				Compile: vec!["Server".to_string()],
			}
		)),
		Disabled_Policy
	);

	for Host in ["None", "WebWorker", "GroveWASM"] {
		assert_eq!(
			Policy_Of(&Record::From_Body(
				"Custom".to_string(),
				RecordBody {
					Route: "Custom".to_string(),

					Shell: "Tauri".to_string(),

					Workbench: "Static".to_string(),

					ExtensionHost: Host.to_string(),

					Transport: "TauriIPC".to_string(),

					Compile: vec!["Static".to_string()],
				}
			)),
			Disabled_Policy,
			"host {Host}"
		);
	}
}

use Vine::Route::{
	Security::Policy::{
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RoutePolicy as Policy,
	},
	Security::PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Environment::Record::{RouteRecordBody as RecordBody, RouteRecordRow as Record},
};
