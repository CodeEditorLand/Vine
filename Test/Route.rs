//! # Vine::Test::Route: route-aware gRPC transport and security policy
//!
//! ## Contract
//!
//! - `Default_Record_Is_Sidecar_Loopback`: with no `Land*` env the record is
//!   `Sidecar/Tauri/Static/CocoonNode/TauriIPC` and the policy is loopback.
//! - `Route_Table_Preserves_Every_Route`: every `R1`-`R43` name and every route
//!   profile name has a row; no duplicate rows; all four transports appear.
//! - `Server_Routes_Disable_Vine`: `Server`, `Static`, `Worker`, `WebWorker`,
//!   `GroveWASM`, `R1`, `R2`, `R4`, `R10`, `R11`, `R15`, `R17`, `R18`, `R19`,
//!   `R34`, `R43` disable Vine gRPC; `Workbench=Server` and
//!   `ExtensionHost=None|WebWorker|GroveWASM` infer `Disabled`.
//! - `Remote_Routes_Require_Tls_NonLoopback`: `Remote`, `R12`, `R20`, `R28`,
//!   `R38` are `Remote` with `TLS=Required`, `LoopbackOnly=false`;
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
//!   (`debug-remote` -> Remote, `debug-server` -> Disabled, `debug-mountain` ->
//!   Loopback).
//! - `Presets_Profiles_And_Overlays_Are_Preserved`: all 23 canonical presets,
//!   39 profiles and 13 overlays are mapped; tier-only overlays return `None`.
//! - `Generated_Route_Table_Matches_Vine_Mirror`: reads Water Emit's
//!   `../Mountain/Configuration/Generated/Water/Route.rs` (176 rows: 4 Route,
//!   120 Combination, 39 Profile, 13 Overlay) and asserts every generated
//!   preset, profile mapping, overlay mapping and valid combination resolves to
//!   the same Vine policy (`Disabled` for `Workbench=Server` or
//!   `ExtensionHost=None|WebWorker|ExtensionHostWorker|GroveWASM`, `Remote` for
//!   `Workbench=RemoteWeb`, else `Loopback`).
//! - `Mountain_Route_Source_Tables_Match_Vine`: reads
//!   `../Mountain/Configuration/Source/Route.rs` `PRESETS` (23), `PROFILES`
//!   (39) and `OVERLAYS` (13) and asserts Vine's `ROUTES` (80), `PROFILES` and
//!   `OVERLAYS` carry the same names and mappings, with each preset resolving
//!   to the same policy.
//! - `Policies_Are_Self_Consistent`: for every row in `ROUTES` the policy
//!   requires a token, `Remote` iff `TLS=Required` and not loopback-only, the
//!   other transports are loopback-only with optional TLS, and
//!   `Allows_Bind`/`Allows_Peer` accept loopback always and non-loopback only
//!   for `Remote`.
//! - `Cocoon_RoutePolicies_Match_Vine`: reads Cocoon's
//!   `../Cocoon/Source/Configuration/Route.ts` `RoutePolicies` table (80 rows)
//!   and asserts every route name maps to the same Vine policy constant
//!   (`Disabled`/`Loopback`/`Bridge`/`Remote`), with no extra or missing rows.
//! - `Wind_RouteCatalog_Matches_Vine`: reads Wind's
//!   `../Wind/Source/Configuration/RouteCatalog.ts` and asserts its `R1`-`R43`
//!   keys are exactly the 43 routes Vine's `ROUTES` carries.
//! - `Remote_Routes_Require_Tls_Env_And_Others_Do_Not`: with
//!   `MOUNTAIN_ENABLE_TLS` unset only `Remote` rows fail `Require_TLS` (naming
//!   the env var) and `Assert_Bind("0.0.0.0:50051")` succeeds only for
//!   `Remote`; with the env set every row passes both.
//! - `Mountain_Env_Names_Match_Vine`: reads Mountain's
//!   `../Mountain/Configuration/Source/Route.rs` `Lookup("...")` names and
//!   asserts they are exactly Vine's `Env*` constants (`LandRoute`,
//!   `LandProfile`, `LandShell`, `LandWorkbench`, `LandExtensionHost`,
//!   `LandTransport`, `LandCompile`).
//! - `R19_And_R23_Are_Disabled_Static_Routes`: pins R19 (static workbench, no
//!   extension host, no server) and R23 (bundled workbench + WebWorker
//!   extension host) to `Disabled_Policy` (loopback-only bind/peer, token
//!   required, TLS optional) and asserts Wind's `RouteCatalog` shapes still
//!   declare those dimensions.
//! - `Every_Profile_Resolves_Through_Env`: sets `LandProfile` to each of the 39
//!   profiles in turn (no `LandRoute`) and asserts `From_Env().Route` is the
//!   mapped preset and `Policy_From_Env()` equals `Profile_Policy(Profile)`.
//! - `VineGRPCWeb_Maps_To_Loopback_Unless_Remote`: `VineGRPCWeb` maps to
//!   `Loopback` for Tauri/Browser Static/Bundled/Sky routes, `Disabled` when
//!   the extension host disables Vine, and `Remote` only for `RemoteWeb`; the
//!   Vine policy enum keeps its four variants.
//! - `Four_Way_Route_Parity_On_Generated_Combinations`: every generated
//!   combination maps to the same policy in Vine/Cocoon and carries the
//!   `VineGRPCWeb` vocabulary/validation in Mountain and Wind.
//!
//! ## Limits
//!
//! - Env-mutating tests serialize on one mutex and restore the variables.
//! - Mirrors the canonical `Mountain::Route` tables until the record moves to a
//!   shared Substrate owner (Vine cannot depend on another Element crate).
//! - Does not resolve profiles/overlays itself for overlays and does not start
//!   a server (see `Test/Security.rs` for the live interceptor test).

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

use Vine::{
	Route::{
		Allows_Bind,
		Allows_Peer,
		Assert_Bind,
		Bridge_Policy,
		Disabled_Policy,
		EnvCompile,
		EnvExtensionHost,
		EnvProfile,
		EnvRoute,
		EnvShell,
		EnvTransport,
		EnvWorkbench,
		From_Env,
		Loopback_Policy,
		OVERLAYS,
		PROFILES,
		Policy,
		Policy_By_Name,
		Policy_From_Env,
		Policy_Of,
		Profile_Policy,
		ROUTES,
		Record,
		Remote_Policy,
		Require_TLS,
		TLS,
		Transport,
	},
	Security::EnableTLSEnv,
};

static ENV_LOCK:Mutex<()> = Mutex::new(());

fn Clear_Env() {
	for Name in {
		let Eliminated:[&str; 8] = [
			EnvRoute,
			EnvProfile,
			EnvShell,
			EnvWorkbench,
			EnvExtensionHost,
			EnvTransport,
			EnvCompile,
			EnableTLSEnv,
		];

		Eliminated
	} {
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
		"GroveWASM",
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
	] {
		assert_eq!(Policy_By_Name(Name), Some(Disabled_Policy), "route {Name}");
	}

	assert_eq!(
		Policy_Of(&Record {
			Route:"Custom".to_string(),

			Shell:"Tauri".to_string(),

			Workbench:"Server".to_string(),

			ExtensionHost:"ServerNode".to_string(),

			Transport:"ServerWS".to_string(),

			Compile:vec!["Server".to_string()],
		}),
		Disabled_Policy
	);

	for Host in ["None", "WebWorker", "GroveWASM"] {
		assert_eq!(
			Policy_Of(&Record {
				Route:"Custom".to_string(),

				Shell:"Tauri".to_string(),

				Workbench:"Static".to_string(),

				ExtensionHost:Host.to_string(),

				Transport:"TauriIPC".to_string(),

				Compile:vec!["Static".to_string()],
			}),
			Disabled_Policy,
			"host {Host}"
		);
	}
}

#[test]
fn Remote_Routes_Require_Tls_NonLoopback() {
	for Name in ["Remote", "R12", "R20", "R28", "R38"] {
		assert_eq!(Policy_By_Name(Name), Some(Remote_Policy), "route {Name}");
	}

	assert_eq!(Remote_Policy.Transport, Transport::Remote);

	assert_eq!(Remote_Policy.TLS, TLS::Required);

	assert!(!Remote_Policy.LoopbackOnly);

	assert!(Remote_Policy.RequireToken);

	assert_eq!(
		Policy_Of(&Record {
			Route:"Custom".to_string(),

			Shell:"Tauri".to_string(),

			Workbench:"RemoteWeb".to_string(),

			ExtensionHost:"ServerNode".to_string(),

			Transport:"ServerWS".to_string(),

			Compile:vec!["Static".to_string()],
		}),
		Remote_Policy
	);
}

#[test]
fn Bridge_Routes_Use_Generic_Envelope() {
	for Name in ["R24", "R24-NodeBridge", "NodeBridge"] {
		assert_eq!(Policy_By_Name(Name), Some(Bridge_Policy), "route {Name}");
	}

	for Name in ["R24-RustParent", "RustParent"] {
		assert_eq!(Policy_By_Name(Name), Some(Loopback_Policy), "route {Name}");
	}

	assert_eq!(
		Policy_Of(&Record {
			Route:"Custom".to_string(),

			Shell:"Tauri".to_string(),

			Workbench:"Static".to_string(),

			ExtensionHost:"CocoonNode".to_string(),

			Transport:"Bridge".to_string(),

			Compile:vec!["Static".to_string()],
		}),
		Bridge_Policy
	);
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

		assert_eq!(Policy.TLS, TLS::Optional, "{Name}");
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

	assert!(
		Assert_Bind(
			"127.0.0.1:50051".parse().unwrap(),
			"Test",
			&Loopback_Policy
		)
		.is_ok()
	);

	let Error =
		Assert_Bind("0.0.0.0:50051".parse().unwrap(), "Test", &Loopback_Policy)
			.expect_err("non-loopback refused on loopback policy");

	assert!(format!("{Error}").contains("loopback"), "{Error}");

	// Remote policy without TLS refuses even a loopback bind.
	assert!(Require_TLS(&Remote_Policy).is_err());

	let Error =
		Assert_Bind("10.0.0.5:50051".parse().unwrap(), "Test", &Remote_Policy)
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

	assert_eq!(From_Env().Route, "Remote");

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

/// Extracts `Name: "Value"` from one generated `Row { ... }` block.
fn Field(Block:&str, Name:&str) -> String {
	let Needle = format!("{Name}: \"");

	let Some(Rest) = Block.split_once(&Needle).map(|(_, Rest)| Rest) else {
		return String::new();
	};

	Rest.split_once('"').map(|(Value, _)| Value.to_string()).unwrap_or_default()
}

/// The policy the generated route dimensions resolve to in Vine.
fn Expected_From_Dims(Workbench:&str, ExtensionHost:&str) -> Policy {
	if Workbench == "Server"
		|| matches!(
			ExtensionHost,
			"None" | "WebWorker" | "ExtensionHostWorker" | "GroveWASM"
		) {
		return Disabled_Policy;
	}

	if Workbench == "RemoteWeb" {
		return Remote_Policy;
	}

	Loopback_Policy
}

#[test]
fn Generated_Route_Table_Matches_Vine_Mirror() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Route.rs");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Mountain Generated/Water/Route.rs");

	let Blocks:Vec<&str> = Text
		.split("\n    Row {")
		.skip(1)
		.map(|Block| Block.split("},").next().unwrap_or(Block))
		.collect();

	let mut Routes = 0usize;

	let mut Combinations = 0usize;

	let mut Profiles = 0usize;

	let mut Overlays = 0usize;

	for Block in Blocks {
		let Kind = Field(Block, "Kind");

		let ID = Field(Block, "ID");

		let Preset = Field(Block, "Route");

		let Workbench = Field(Block, "Workbench");

		let ExtensionHost = Field(Block, "ExtensionHost");

		let Transport = Field(Block, "Transport");

		match Kind.as_str() {
			"Route" => {
				Routes += 1;

				assert_eq!(
					Policy_By_Name(&ID),
					Some(Expected_From_Dims(&Workbench, &ExtensionHost)),
					"generated route {ID}"
				);
			},

			"Combination" => {
				Combinations += 1;

				assert_eq!(
					Policy_Of(&Record {
						Route:"Combination".to_string(),

						Shell:Field(Block, "Shell"),

						Workbench:Workbench.clone(),

						ExtensionHost:ExtensionHost.clone(),

						Transport:Transport.clone(),

						Compile:Vec::new(),
					}),
					Expected_From_Dims(&Workbench, &ExtensionHost),
					"combination {ID}"
				);
			},

			"Profile" => {
				Profiles += 1;

				let Name = ID.strip_prefix("Profile/").unwrap_or(&ID);

				assert_eq!(
					PROFILES
						.iter()
						.find(|(Each, _)| *Each == Name)
						.map(|(_, Mapped)| *Mapped),
					Some(Preset.as_str()),
					"profile {Name}"
				);
			},

			"Overlay" => {
				Overlays += 1;

				let Name = ID.strip_prefix("Overlay/").unwrap_or(&ID);

				let Mapped = OVERLAYS
					.iter()
					.find(|(Each, _)| *Each == Name)
					.map(|(_, Preset)| *Preset);

				if Preset == "Unchanged" {
					assert_eq!(Mapped, Some(None), "tier-only overlay {Name}");
				} else {
					assert_eq!(
						Mapped,
						Some(Some(Preset.as_str())),
						"overlay {Name}"
					);
				}
			},

			Other => panic!("unexpected generated row kind {Other}"),
		}
	}

	assert_eq!(Routes, 4, "generated Route rows");

	assert_eq!(Combinations, 120, "generated valid combinations");

	assert_eq!(Profiles, 39, "generated Profile rows");

	assert_eq!(Overlays, 13, "generated Overlay rows");
}

/// The text of one `pub const <Name>... = [...];` table in a Rust source.
fn Section(Text:&str, Name:&str) -> String {
	let Needle = format!("pub const {Name}");

	let Some((_, Rest)) = Text.split_once(&Needle) else {
		return String::new();
	};

	Rest.split_once("\n];")
		.map(|(Body, _)| Body.to_string())
		.unwrap_or_default()
}

/// All double-quoted strings in one chunk, in order.
fn Quotes(Chunk:&str) -> Vec<String> {
	let mut Out = Vec::new();

	let mut Rest = Chunk;

	while let Some((_, After)) = Rest.split_once('"') {
		let Some((Value, Tail)) = After.split_once('"') else {
			break;
		};

		Out.push(Value.to_string());

		Rest = Tail;
	}

	Out
}

#[test]
fn Mountain_Route_Source_Tables_Match_Vine() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Source")
		.join("Route.rs");

	let Text =
		std::fs::read_to_string(&Path).expect("read Mountain Source/Route.rs");

	// PROFILES: ("profile", "Preset")
	let mut Mountain_Profiles:Vec<(String, String)> =
		Section(&Text, "PROFILES")
			.lines()
			.filter(|Line| Line.contains("(\""))
			.filter_map(|Line| {
				let Values = Quotes(Line);

				(Values.len() == 2)
					.then(|| (Values[0].clone(), Values[1].clone()))
			})
			.collect();

	Mountain_Profiles.sort();

	let mut Vine_Profiles:Vec<(String, String)> = PROFILES
		.iter()
		.map(|(Profile, Preset)| (Profile.to_string(), Preset.to_string()))
		.collect();

	Vine_Profiles.sort();

	assert_eq!(Mountain_Profiles.len(), 39);

	assert_eq!(Vine_Profiles, Mountain_Profiles, "profile mappings");

	// OVERLAYS: ("Overlay", Some("Preset") | None)
	let mut Mountain_Overlays:Vec<(String, Option<String>)> =
		Section(&Text, "OVERLAYS")
			.lines()
			.filter(|Line| Line.contains("(\""))
			.filter_map(|Line| {
				let Values = Quotes(Line);

				if Values.is_empty() {
					return None;
				}

				let Preset = if Line.contains("Some(") && Values.len() >= 2 {
					Some(Values[1].clone())
				} else {
					None
				};

				Some((Values[0].clone(), Preset))
			})
			.collect();

	Mountain_Overlays.sort();

	let mut Vine_Overlays:Vec<(String, Option<String>)> = OVERLAYS
		.iter()
		.map(|(Overlay, Preset)| {
			(Overlay.to_string(), Preset.map(str::to_string))
		})
		.collect();

	Vine_Overlays.sort();

	assert_eq!(Mountain_Overlays.len(), 13);

	assert_eq!(Vine_Overlays, Mountain_Overlays, "overlay mappings");

	// PRESETS: (Name, Shell, Workbench, ExtensionHost, Transport, Compile)
	let Preset_Section = Section(&Text, "PRESETS");

	let mut Presets = 0usize;

	for Chunk in Preset_Section.split("),") {
		let Values = Quotes(Chunk);

		if Values.len() != 6 {
			continue;
		}

		let Name = &Values[0];

		assert_eq!(
			Policy_By_Name(Name),
			Some(Expected_From_Dims((&Values[2]), (&Values[3]))),
			"preset {Name}"
		);

		Presets += 1;
	}

	assert_eq!(Presets, 23, "Mountain presets");

	assert_eq!(ROUTES.len(), 80, "Vine ROUTES rows");
}

#[test]
fn Policies_Are_Self_Consistent() {
	let Loopback:std::net::IpAddr = "127.0.0.1".parse().unwrap();

	let Non_Loopback:std::net::IpAddr = "10.0.0.5".parse().unwrap();

	for (Name, Policy) in ROUTES {
		assert!(Policy.RequireToken, "{Name}: token required");

		let Is_Remote = Policy.Transport == Transport::Remote;

		assert_eq!(Is_Remote, Policy.TLS == TLS::Required, "{Name}: TLS rule");

		assert_eq!(Is_Remote, !Policy.LoopbackOnly, "{Name}: loopback rule");

		if !Is_Remote {
			assert_eq!(Policy.TLS, TLS::Optional, "{Name}: optional TLS");
		}

		assert!(Allows_Bind(Policy, Loopback), "{Name}: loopback bind");

		assert_eq!(
			Allows_Bind(Policy, Non_Loopback),
			Is_Remote,
			"{Name}: non-loopback bind"
		);

		assert_eq!(
			Allows_Peer(Policy, Non_Loopback),
			Is_Remote,
			"{Name}: non-loopback peer"
		);
	}
}

#[test]
fn Cocoon_RoutePolicies_Match_Vine() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Cocoon")
		.join("Source")
		.join("Configuration")
		.join("Route.ts");

	let Text = std::fs::read_to_string(&Path).expect("read Cocoon Route.ts");

	let Section = Text
		.split("export const RoutePolicies")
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

/// Stable label for one policy transport, matching Cocoon's constant names.
fn Policy_Label(Policy:&Policy) -> &'static str {
	match Policy.Transport {
		Transport::Disabled => "DisabledPolicy",

		Transport::Loopback => "LoopbackPolicy",

		Transport::Bridge => "BridgePolicy",

		Transport::Remote => "RemotePolicy",
	}
}

#[test]
fn Wind_RouteCatalog_Matches_Vine() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Wind")
		.join("Source")
		.join("Configuration")
		.join("RouteCatalog.ts");

	let Text =
		std::fs::read_to_string(&Path).expect("read Wind RouteCatalog.ts");

	let Section = Text
		.split("export const RouteCatalog")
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

#[test]
fn Remote_Routes_Require_Tls_Env_And_Others_Do_Not() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	let Bind:std::net::SocketAddr = "0.0.0.0:50051".parse().unwrap();

	for (Name, Policy) in ROUTES {
		let Is_Remote = Policy.Transport == Transport::Remote;

		if Is_Remote {
			let Error = Require_TLS(Policy).expect_err("remote requires tls");

			assert!(
				format!("{Error}").contains(EnableTLSEnv),
				"{Name}: error names the env: {Error}"
			);

			assert!(
				Assert_Bind(Bind, Name, Policy).is_err(),
				"{Name}: non-loopback bind refused without tls"
			);
		} else {
			assert!(Require_TLS(Policy).is_ok(), "{Name}: tls optional");

			assert!(
				Assert_Bind(Bind, Name, Policy).is_err(),
				"{Name}: non-loopback bind refused"
			);
		}
	}

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");
	}

	for (Name, Policy) in ROUTES {
		assert!(Require_TLS(Policy).is_ok(), "{Name}: tls enabled");

		let Is_Remote = Policy.Transport == Transport::Remote;

		assert_eq!(
			Assert_Bind(Bind, Name, Policy).is_ok(),
			Is_Remote,
			"{Name}: non-loopback bind with tls"
		);
	}

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);
	}
}

#[test]
fn Mountain_Env_Names_Match_Vine() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Source")
		.join("Route.rs");

	let Text = std::fs::read_to_string(&Path).expect("read Mountain Route.rs");

	let mut Mountain:Vec<String> = Vec::new();

	let mut Rest = Text.as_str();

	while let Some(Pos) = Rest.find("Lookup(\"") {
		let After = &Rest[Pos + "Lookup(\"".len()..];

		if let Some(End) = After.find('"') {
			Mountain.push(After[..End].to_string());

			Rest = &After[End..];
		} else {
			break;
		}
	}

	Mountain.sort();

	Mountain.dedup();

	let mut Vine:Vec<String> = [
		EnvRoute,
		EnvProfile,
		EnvShell,
		EnvWorkbench,
		EnvExtensionHost,
		EnvTransport,
		EnvCompile,
	]
	.iter()
	.map(|Name| Name.to_string())
	.collect();

	Vine.sort();

	assert_eq!(Mountain, Vine, "Mountain/Vine route env names");
}

#[test]
fn R19_And_R23_Are_Disabled_Static_Routes() {
	let Loopback:std::net::IpAddr = "127.0.0.1".parse().unwrap();

	let Non_Loopback:std::net::IpAddr = "0.0.0.0".parse().unwrap();

	for (Name, Workbench, ExtensionHost) in
		[("R19", "Static", "None"), ("R23", "Bundled", "WebWorker")]
	{
		let Policy = Policy_By_Name(Name)
			.unwrap_or_else(|| panic!("{Name} must be in ROUTES"));

		assert_eq!(Policy.Transport, Transport::Disabled, "{Name} transport");

		assert!(Policy.RequireToken, "{Name} token");

		assert_eq!(Policy.TLS, TLS::Optional, "{Name} tls");

		assert!(Policy.LoopbackOnly, "{Name} loopback only");

		assert_eq!(Policy, Disabled_Policy, "{Name} policy");

		assert!(
			Expected_From_Dims(Workbench, ExtensionHost) == Disabled_Policy,
			"{Name} dims rule"
		);

		assert!(Allows_Bind(&Policy, Loopback), "{Name} loopback bind");

		assert!(
			!Allows_Bind(&Policy, Non_Loopback),
			"{Name} non-loopback bind"
		);

		assert!(Allows_Peer(&Policy, Loopback), "{Name} loopback peer");

		assert!(
			!Allows_Peer(&Policy, Non_Loopback),
			"{Name} non-loopback peer"
		);

		assert!(Require_TLS(&Policy).is_ok(), "{Name} tls optional");
	}

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Wind")
		.join("Source")
		.join("Configuration")
		.join("RouteCatalog.ts");

	let Text =
		std::fs::read_to_string(&Path).expect("read Wind RouteCatalog.ts");

	for (Name, Expected) in [
		(
			"R19",
			&[
				"ExtensionHost: \"None\"",
				"Compile: [\"Static\"]",
				"Workbench: \"Static\"",
			][..],
		),
		(
			"R23",
			&[
				"ExtensionHost: \"WebWorker\"",
				"Compile: [\"Static\", \"ExtensionHostWorker\"]",
				"Workbench: \"Bundled\"",
				"Transport: \"None\"",
			][..],
		),
	] {
		let Start = Text
			.find(&format!("{Name}: {{"))
			.unwrap_or_else(|| panic!("Wind catalog has {Name}"));

		let Block = &Text[Start..];

		let End = Block.find("\n	},").unwrap_or(Block.len());

		let Block = &Block[..End];

		for Needle in Expected {
			assert!(
				Block.contains(Needle),
				"{Name} catalog must keep `{Needle}`"
			);
		}
	}
}

#[test]
fn Every_Profile_Resolves_Through_Env() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnvRoute);
	}

	for (Profile, Preset) in PROFILES {
		// SAFETY: serialized by ENV_LOCK.
		unsafe {
			std::env::set_var(EnvProfile, Profile);
		}

		assert_eq!(From_Env().Route, *Preset, "profile {Profile} route");

		assert_eq!(
			Policy_From_Env(),
			Profile_Policy(Profile).expect("profile policy"),
			"profile {Profile} policy"
		);
	}

	Clear_Env();
}

#[test]
fn VineGRPCWeb_Maps_To_Loopback_Unless_Remote() {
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
		std::fs::read_to_string(Root.join("Configuration/Source/Route.rs"))
			.expect("read Vine Route.rs");

	let Policy_Enum = Source
		.split("pub enum Transport")
		.nth(1)
		.and_then(|Rest| Rest.split('}').next())
		.unwrap_or("");

	assert!(
		!Policy_Enum.contains("VineGRPCWeb"),
		"Vine policy enum must not add VineGRPCWeb"
	);
}

#[test]
fn Four_Way_Route_Parity_On_Generated_Combinations() {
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
	let Mountain = std::fs::read_to_string(
		Root.join("../Mountain/Configuration/Source/Route.rs"),
	)
	.expect("read Mountain Route.rs");

	assert!(
		Mountain.contains("VineGRPCWeb => \"VineGRPCWeb\"")
			&& Mountain.contains("Transport::Enum::VineGRPCWeb"),
		"Mountain Transport enum must carry VineGRPCWeb"
	);

	let Mountain_Presets = Section(&Mountain, "PRESETS");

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
	let Wind = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route.ts"),
	)
	.expect("read Wind Route.ts");

	let Transport_Type = Wind
		.split("export type TransportValue")
		.nth(1)
		.and_then(|Rest| Rest.split(';').next())
		.unwrap_or("");

	assert!(
		Transport_Type.contains("\"VineGRPC\"")
			&& Transport_Type.contains("\"VineGRPCWeb\""),
		"Wind TransportValue must carry VineGRPC and VineGRPCWeb"
	);

	let Validate = Wind
		.split("export function ValidateRoute")
		.nth(1)
		.and_then(|Rest| Rest.split("\nexport function ").next())
		.unwrap_or("");

	assert!(
		Validate.contains("VineGRPCWeb") && Validate.contains("VineGRPC"),
		"Wind ValidateRoute must validate VineGRPC and VineGRPCWeb"
	);

	let Select = Wind
		.split("export function SelectTransport")
		.nth(1)
		.and_then(|Rest| Rest.split("\n}").next())
		.unwrap_or("");

	assert!(
		Select.contains("VineGRPCWeb") && Select.contains("\"VineGRPC\""),
		"Wind SelectTransport must select VineGRPC and VineGRPCWeb"
	);

	// Cocoon: record parsing stays transport-generic, PolicyOf stays
	// transport-neutral and the preset/policy tables carry the new rows.
	let Cocoon = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route.ts"),
	)
	.expect("read Cocoon Route.ts");

	assert!(
		Cocoon.contains("EnvValue(\"LandTransport\"")
			&& Cocoon.contains("Record.Transport === \"Bridge\""),
		"Cocoon RouteFromEnv/PolicyOf must stay transport-generic"
	);

	for Name in [
		"VineGRPC",
		"VineGRPCWeb",
		"SkyVineGRPCWeb",
		"BundledVineGRPCWeb",
		"WorkerVineGRPCWeb",
	] {
		assert!(
			Cocoon.contains(&format!("[\"{Name}\", ")),
			"Cocoon RoutePolicies must carry {Name}"
		);

		assert!(
			Cocoon.contains(&format!("Name: \"{Name}\"")),
			"Cocoon MountainPresets must carry {Name}"
		);
	}
}
