//! # Vine::Test::Route: route-aware gRPC transport and security policy
//!
//! ## Contract
//!
//! - `Default_Record_Is_Sidecar_Loopback`: with no `Land*` env the record is
//!   `Sidecar/Tauri/Static/CocoonNode/TauriIPC` and the policy is loopback.
//! - `Route_Table_Preserves_Every_Route`: every `R1`-`R43` name and every route
//!   profile name has a row; no duplicate rows; all four transports appear.
//! - `Server_Routes_Disable_Vine`: `Server`, `Static`, `Worker`, `WebWorker`,
//!   `GroveWasm`, `R1`, `R2`, `R4`, `R10`, `R11`, `R15`, `R17`, `R18`, `R19`,
//!   `R34`, `R43` disable Vine gRPC; `Workbench=Server` and
//!   `ExtensionHost=None|WebWorker|GroveWasm` infer `Disabled`.
//! - `Remote_Routes_Require_Tls_NonLoopback`: `Remote`, `R12`, `R20`, `R28`,
//!   `R38` are `Remote` with `Tls=Required`, `LoopbackOnly=false`;
//!   `Workbench=RemoteWeb` infers `Remote`.
//! - `Bridge_Routes_Use_Generic_Envelope`: `R24`, `R24-NodeBridge`,
//!   `NodeBridge` are `Bridge`; `R24-RustParent`/`RustParent` stay loopback;
//!   `Transport=Bridge` infers `Bridge`.
//! - `Headless_And_Multi_Routes_Stay_Loopback`: `R33`, `R35`-`R37`, `Headless`,
//!   `MultiWindow`, `MultiWorkspace`, `MultiHost` stay loopback with token.
//! - `Allows_Bind_And_Peer_Follow_Policy`: loopback addresses always pass;
//!   non-loopback passes only for a `Remote` policy.
//! - `Assert_Bind_Refuses_NonLoopback_And_Requires_Tls_For_Remote`: loopback
//!   policy refuses `0.0.0.0`; remote policy refuses while TLS is disabled and
//!   accepts `0.0.0.0` when `MOUNTAIN_ENABLE_TLS` is enabled.
//! - `Policy_From_Env_Reads_Route_Record`: `LandRoute`/`LandShell`/
//!   `LandWorkbench`/`LandExtensionHost`/`LandTransport`/`LandCompile` fill the
//!   record and select the policy; `LandProfile` maps a profile onto its preset
//!   (`debug-remote` -> Remote, `debug-server` -> Disabled,
//!   `debug-mountain` -> Loopback).
//! - `Presets_Profiles_And_Overlays_Are_Preserved`: all 15 canonical presets,
//!   35 profiles and 13 overlays are mapped; tier-only overlays return `None`.
//!
//! ## Limits
//!
//! - Env-mutating tests serialize on one mutex and restore the variables.
//! - Mirrors the canonical `Mountain::Route` tables until the record moves to a
//!   shared Substrate owner (Vine cannot depend on another Element crate).
//! - Does not resolve profiles/overlays itself for overlays and does not
//!   start a server (see `Test/Security.rs` for the live interceptor test).

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::sync::Mutex;

use Vine::Route::{
	Allows_Bind, Allows_Peer, Assert_Bind, Bridge_Policy, Disabled_Policy,
	EnvCompile, EnvExtensionHost, EnvProfile, EnvRoute, EnvShell, EnvTransport,
	EnvWorkbench, From_Env, Loopback_Policy, OVERLAYS, PROFILES, Policy,
	Policy_By_Name, Policy_From_Env, Policy_Of, Profile_Policy, ROUTES,
	Record, Remote_Policy, Require_TLS, Tls, Transport,
};

use Vine::Security::EnableTLSEnv;

static ENV_LOCK:Mutex<()> = Mutex::new(());

const ENV_NAMES:[&str; 8] = [
	EnvRoute,
	EnvProfile,
	EnvShell,
	EnvWorkbench,
	EnvExtensionHost,
	EnvTransport,
	EnvCompile,
	EnableTLSEnv,
];

fn Clear_Env() {
	for Name in ENV_NAMES {
		// SAFETY: every env test holds ENV_LOCK.
		unsafe {
			std::env::remove_var(Name);
		}
	}
}

#[test]
fn Default_Record_Is_Sidecar_Loopback() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	let Record = From_Env();

	assert_eq!(Record.Route, "Sidecar");

	assert_eq!(Record.Shell, "Tauri");

	assert_eq!(Record.Workbench, "Static");

	assert_eq!(Record.ExtensionHost, "CocoonNode");

	assert_eq!(Record.Transport, "TauriIPC");

	assert_eq!(Record.Compile, vec!["Static", "ExtensionHost"]);

	assert_eq!(Policy_From_Env(), Loopback_Policy);
}

#[test]
fn Route_Table_Preserves_Every_Route() {
	for Index in 1..=43 {
		let Name = format!("R{Index}");

		assert!(Policy_By_Name(&Name).is_some(), "missing route {Name}");
	}

	for Name in [
		"Server",
		"Static",
		"Sidecar",
		"IPC",
		"Remote",
		"NodeBridge",
		"RustParent",
		"Headless",
		"MultiWindow",
		"MultiWorkspace",
		"MultiHost",
		"Embedded",
		"Minimal",
		"Portable",
		"Offline",
		"HotReload",
		"Smoke",
		"Worker",
		"WebWorker",
		"GroveWasm",
		"InProcess",
	] {
		assert!(Policy_By_Name(Name).is_some(), "missing profile {Name}");
	}

	let mut Seen:Vec<&str> = ROUTES.iter().map(|(Name, _)| *Name).collect();

	let Total = Seen.len();

	Seen.sort();

	Seen.dedup();

	assert_eq!(Seen.len(), Total, "duplicate route rows");

	for Mode in [
		Transport::Disabled,
		Transport::Loopback,
		Transport::Bridge,
		Transport::Remote,
	] {
		assert!(
			ROUTES.iter().any(|(_, Policy)| Policy.Transport == Mode),
			"no row for {Mode:?}"
		);
	}
}

#[test]
fn Server_Routes_Disable_Vine() {
	for Name in [
		"Server", "Static", "Worker", "WebWorker", "GroveWasm", "R1", "R2", "R4",
		"R10", "R11", "R15", "R17", "R18", "R19", "R34", "R43",
	] {
		assert_eq!(
			Policy_By_Name(Name),
			Some(Disabled_Policy),
			"route {Name}"
		);
	}

	let Server_Workbench = Record {
		Route:"Custom".to_string(),
		Shell:"Tauri".to_string(),
		Workbench:"Server".to_string(),
		ExtensionHost:"ServerNode".to_string(),
		Transport:"ServerWS".to_string(),
		Compile:vec!["Server".to_string()],
	};

	assert_eq!(Policy_Of(&Server_Workbench), Disabled_Policy);

	for Host in ["None", "WebWorker", "GroveWasm"] {
		let No_Host = Record {
			Route:"Custom".to_string(),
			Shell:"Tauri".to_string(),
			Workbench:"Static".to_string(),
			ExtensionHost:Host.to_string(),
			Transport:"TauriIPC".to_string(),
			Compile:vec!["Static".to_string()],
		};

		assert_eq!(Policy_Of(&No_Host), Disabled_Policy, "host {Host}");
	}
}

#[test]
fn Remote_Routes_Require_Tls_NonLoopback() {
	for Name in ["Remote", "R12", "R20", "R28", "R38"] {
		assert_eq!(
			Policy_By_Name(Name),
			Some(Remote_Policy),
			"route {Name}"
		);
	}

	assert_eq!(Remote_Policy.Transport, Transport::Remote);

	assert_eq!(Remote_Policy.Tls, Tls::Required);

	assert!(!Remote_Policy.LoopbackOnly);

	assert!(Remote_Policy.RequireToken);

	let Remote_Web = Record {
		Route:"Custom".to_string(),
		Shell:"Tauri".to_string(),
		Workbench:"RemoteWeb".to_string(),
		ExtensionHost:"ServerNode".to_string(),
		Transport:"ServerWS".to_string(),
		Compile:vec!["Static".to_string()],
	};

	assert_eq!(Policy_Of(&Remote_Web), Remote_Policy);
}

#[test]
fn Bridge_Routes_Use_Generic_Envelope() {
	for Name in ["R24", "R24-NodeBridge", "NodeBridge"] {
		assert_eq!(
			Policy_By_Name(Name),
			Some(Bridge_Policy),
			"route {Name}"
		);
	}

	for Name in ["R24-RustParent", "RustParent"] {
		assert_eq!(
			Policy_By_Name(Name),
			Some(Loopback_Policy),
			"route {Name}"
		);
	}

	let Bridge_Transport = Record {
		Route:"Custom".to_string(),
		Shell:"Tauri".to_string(),
		Workbench:"Static".to_string(),
		ExtensionHost:"CocoonNode".to_string(),
		Transport:"Bridge".to_string(),
		Compile:vec!["Static".to_string()],
	};

	assert_eq!(Policy_Of(&Bridge_Transport), Bridge_Policy);
}

#[test]
fn Headless_And_Multi_Routes_Stay_Loopback() {
	for Name in [
		"R33",
		"R35",
		"R36",
		"R37",
		"Headless",
		"MultiWindow",
		"MultiWorkspace",
		"MultiHost",
	] {
		let Policy = Policy_By_Name(Name).unwrap_or_else(|| panic!("{Name}"));

		assert_eq!(Policy.Transport, Transport::Loopback, "{Name}");

		assert!(Policy.RequireToken, "{Name}");

		assert!(Policy.LoopbackOnly, "{Name}");

		assert_eq!(Policy.Tls, Tls::Optional, "{Name}");
	}
}

#[test]
fn Allows_Bind_And_Peer_Follow_Policy() {
	assert!(Allows_Bind(&Loopback_Policy, "127.0.0.1".parse().unwrap()));

	assert!(Allows_Bind(&Loopback_Policy, "::1".parse().unwrap()));

	assert!(!Allows_Bind(&Loopback_Policy, "0.0.0.0".parse().unwrap()));

	assert!(!Allows_Bind(&Loopback_Policy, "10.0.0.5".parse().unwrap()));

	assert!(!Allows_Peer(&Loopback_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Bind(&Remote_Policy, "127.0.0.1".parse().unwrap()));

	assert!(Allows_Bind(&Remote_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Peer(&Remote_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Bind(&Bridge_Policy, "127.0.0.1".parse().unwrap()));

	assert!(!Allows_Bind(&Bridge_Policy, "10.0.0.5".parse().unwrap()));
}

#[test]
fn Assert_Bind_Refuses_NonLoopback_And_Requires_Tls_For_Remote() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	assert!(Assert_Bind("127.0.0.1:50051".parse().unwrap(), "Test", &Loopback_Policy).is_ok());

	let Error = Assert_Bind("0.0.0.0:50051".parse().unwrap(), "Test", &Loopback_Policy)
		.expect_err("non-loopback refused on loopback policy");

	assert!(format!("{Error}").contains("loopback"), "{Error}");

	// Remote policy without TLS refuses even a loopback bind.
	assert!(Require_TLS(&Remote_Policy).is_err());

	let Error = Assert_Bind("10.0.0.5:50051".parse().unwrap(), "Test", &Remote_Policy)
		.expect_err("remote requires TLS");

	assert!(
		format!("{Error}").contains(EnableTLSEnv),
		"error names the TLS env: {Error}"
	);

	// SAFETY: serialized by ENV_LOCK; no other test reads EnableTLSEnv here.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");
	}

	assert!(Require_TLS(&Remote_Policy).is_ok());

	assert!(
		Assert_Bind("10.0.0.5:50051".parse().unwrap(), "Test", &Remote_Policy)
			.is_ok()
	);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);
	}
}

#[test]
fn Policy_From_Env_Reads_Route_Record() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvRoute, "Remote");
		std::env::set_var(EnvShell, "Tauri");
		std::env::set_var(EnvWorkbench, "RemoteWeb");
		std::env::set_var(EnvExtensionHost, "ServerNode");
		std::env::set_var(EnvTransport, "ServerWS");
		std::env::set_var(EnvCompile, "Static");
	}

	let Record = From_Env();

	assert_eq!(Record.Route, "Remote");

	assert_eq!(Record.Workbench, "RemoteWeb");

	assert_eq!(Record.Compile, vec!["Static"]);

	assert_eq!(Policy_From_Env(), Remote_Policy);

	Clear_Env();
}

#[test]
fn Presets_Profiles_And_Overlays_Are_Preserved() {
	// The 15 canonical Mountain presets.
	for (Name, Policy) in [
		("Bundled", Loopback_Policy),
		("Electron", Loopback_Policy),
		("Embedded", Loopback_Policy),
		("Headless", Loopback_Policy),
		("Ipc", Loopback_Policy),
		("Minimal", Disabled_Policy),
		("Remote", Remote_Policy),
		("Server", Disabled_Policy),
		("ServerBrowser", Disabled_Policy),
		("ServerNode", Disabled_Policy),
		("Sidecar", Loopback_Policy),
		("Sky", Loopback_Policy),
		("Static", Disabled_Policy),
		("Worker", Disabled_Policy),
		("WorkerBrowser", Disabled_Policy),
	] {
		assert_eq!(Policy_By_Name(Name), Some(Policy), "preset {Name}");
	}

	assert_eq!(PROFILES.len(), 35);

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

	let Bundled = OVERLAYS.iter().find(|(Name, _)| *Name == "Bundled");

	assert_eq!(Bundled, Some(&("Bundled", Some("Bundled"))));

	assert_eq!(Vine::Route::Overlay_Policy("Bundled"), Some(Loopback_Policy));

	assert_eq!(Vine::Route::Overlay_Policy("RustOnly"), None);

	assert_eq!(Vine::Route::Overlay_Policy("Full"), None);
}

#[test]
fn LandProfile_Selects_Policy_When_LandRoute_Is_Absent() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-remote");
	}

	let Record = From_Env();

	assert_eq!(Record.Route, "Remote");

	assert_eq!(Policy_From_Env(), Remote_Policy);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-server");
	}

	assert_eq!(Policy_From_Env(), Disabled_Policy);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-mountain");
	}

	assert_eq!(Policy_From_Env(), Loopback_Policy);

	// LandRoute wins over LandProfile.
	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvRoute, "Sidecar");
	}

	assert_eq!(From_Env().Route, "Sidecar");

	Clear_Env();
}
