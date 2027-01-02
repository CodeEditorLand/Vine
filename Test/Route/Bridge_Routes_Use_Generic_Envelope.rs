//! # Route::Bridge_Routes_Use_Generic_Envelope: bridge routes use the generic envelope

#[test]
fn Fn() {
	for Name in ["R24", "R24-NodeBridge", "NodeBridge"] {
		assert_eq!(Policy_By_Name(Name), Some(Bridge_Policy), "route {Name}");
	}

	for Name in ["R24-RustParent", "RustParent"] {
		assert_eq!(Policy_By_Name(Name), Some(Loopback_Policy), "route {Name}");
	}

	assert_eq!(
		Policy_Of(&Record::From_Body(
			"Custom".to_string(),
			RecordBody {
				Route: "Custom".to_string(),

				Shell: "Tauri".to_string(),

				Workbench: "Static".to_string(),

				ExtensionHost: "CocoonNode".to_string(),

				Transport: "Bridge".to_string(),

				Compile: vec!["Static".to_string()],
			}
		)),
		Bridge_Policy
	);
}

use Vine::Route::{
	Security::Policy::{
		BridgePolicy::Const as Bridge_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RoutePolicy as Policy,
	},
	Security::PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Environment::Record::{RouteRecordBody as RecordBody, RouteRecordRow as Record},
};
