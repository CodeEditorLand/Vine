//! # Route::Presets_Profiles_And_Overlays_Are_Preserved: all tables are preserved

#[test]
fn Fn() {

	// The 23 canonical Mountain presets.
	for (Name, Policy) in [
		("Bundled", Loopback_Policy),

		("BundledVineGRPCWeb", Loopback_Policy),

		("Electron", Loopback_Policy),

		("Embedded", Loopback_Policy),

		("Grove", Disabled_Policy),

		("GroveWeb", Disabled_Policy),

		("Headless", Loopback_Policy),

		("HeadlessWorker", Disabled_Policy),

		("IPC", Loopback_Policy),

		("Minimal", Disabled_Policy),

		("Remote", Remote_Policy),

		("Server", Disabled_Policy),

		("ServerBrowser", Disabled_Policy),

		("ServerNode", Disabled_Policy),

		("Sidecar", Loopback_Policy),

		("Sky", Loopback_Policy),

		("SkyVineGRPCWeb", Loopback_Policy),

		("Static", Disabled_Policy),

		("VineGRPC", Loopback_Policy),

		("VineGRPCWeb", Loopback_Policy),

		("Worker", Disabled_Policy),

		("WorkerBrowser", Disabled_Policy),

		("WorkerVineGRPCWeb", Disabled_Policy),
	] {
		assert_eq!(Policy_By_Name(Name), Some(Policy), "preset {Name}");
	}

	assert_eq!(PROFILES.len(), 39);

	for (Profile, Preset) in PROFILES {
		assert!(
			Policy_By_Name(Preset).is_some(),

			"profile {Profile} preset {Preset}"
		);

		assert_eq!(
			Profile_Policy(Profile),

			Policy_By_Name(Preset),

			"profile {Profile}"
		);
	}

	assert_eq!(Profile_Policy("debug-remote"), Some(Remote_Policy));

	assert_eq!(Profile_Policy("debug-server"), Some(Disabled_Policy));

	assert_eq!(Profile_Policy("debug-mountain"), Some(Loopback_Policy));

	assert_eq!(Profile_Policy("web-browser"), Some(Disabled_Policy));

	assert_eq!(OVERLAYS.len(), 13);

	assert_eq!(
		OVERLAYS.iter().find(|(Name, _)| *Name == "Bundled"),

		Some(&("Bundled", Some("Bundled")))
	);

	assert_eq!(
		Vine::Route::PolicyResolve::Overlay_Policy::Fn("Bundled"),

		Some(Loopback_Policy)
	);

	assert_eq!(
		Vine::Route::PolicyResolve::Overlay_Policy::Fn("RustOnly"),

		None
	);

	assert_eq!(Vine::Route::PolicyResolve::Overlay_Policy::Fn("Full"), None);
}

use Vine::Route::{
	Policy::{
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
	},
	PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Profile_Policy::Fn as Profile_Policy,
	},
	Table::{Overlays::Const as OVERLAYS, Profiles::Const as PROFILES},
};
