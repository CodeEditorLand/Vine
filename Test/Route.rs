//! # Vine::Test::Route: route-aware gRPC transport and security policy
//!
//! ## Contract
//!
//! Each test is one leaf under `Test/Route/` with `Fn` as the test function;
//! the shared env mutex and text-table helpers are sibling helper leaves.
//!
//! - `Default_Record_Is_Sidecar_Loopback`: with no `Land*` env the record is
//!   `Sidecar/Tauri/Static/CocoonNode/TauriIPC` and the policy is loopback.
//! - `Route_Table_Preserves_Every_Route`: every `R1`-`R43` name and every route
//!   profile name has a row; no duplicate rows; all four transports appear.
//! - `Server_Routes_Disable_Vine`: `Server`, `Static`, `Worker`, `WebWorker`,
//!   `GroveWASM`, `R1`, `R2`, `R4`, `R10`, `R11`, `R15`, `R17`, `R18`, `R19`,
//!   `R34`, `R43` disable Vine gRPC; `Workbench=Server` and
//!   `ExtensionHost=None|WebWorker|GroveWASM` infer `Disabled`.
//! - `Remote_Routes_Require_TLS_NonLoopback`: `Remote`, `R12`, `R20`, `R28`,
//!   `R38` are `Remote` with `TLS=Required`, `LoopbackOnly=false`;
//!   `Workbench=RemoteWeb` infers `Remote`.
//! - `Bridge_Routes_Use_Generic_Envelope`: `R24`, `R24-NodeBridge`,
//!   `NodeBridge` are `Bridge`; `R24-RustParent`/`RustParent` stay loopback;
//!   `Transport=Bridge` infers `Bridge`.
//! - `Headless_And_Multi_Routes_Stay_Loopback`: `R33`, `R35`-`R37`, `Headless`,
//!   `MultiWindow`, `MultiWorkspace`, `MultiHost` stay loopback with token.
//! - `Allows_Bind_And_Peer_Follow_Policy`: loopback addresses always pass;
//!   non-loopback passes only for a `Remote` policy.
//! - `Assert_Bind_Refuses_NonLoopback_And_Requires_TLS_For_Remote`: loopback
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
//! - `Mountain_Route_Source_Tables_Match_Vine`: reads Common's `Domain::Route`
//!   tables under `../Common/Configuration/Source/Domain/Route/`
//!   (`Profiles.rs`, `Overlays.rs`, `Presets.rs`; re-exported by Mountain's
//!   `Route::Table`; `Const` tables: 23 presets, 39 profiles, 13 overlays) and
//!   asserts Vine's `ROUTES` (80), `PROFILES` and `OVERLAYS` carry the same
//!   names and mappings, with each preset resolving to the same policy.
//! - `Policies_Are_Self_Consistent`: for every row in `ROUTES` the policy
//!   requires a token, `Remote` iff `TLS=Required` and not loopback-only, the
//!   other transports are loopback-only with optional TLS, and
//!   `Allows_Bind`/`Allows_Peer` accept loopback always and non-loopback only
//!   for `Remote`.
//! - `Cocoon_RoutePolicies_Match_Vine`: reads Cocoon's
//!   `../Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts` table (80
//!   rows) and asserts every route name maps to the same Vine policy constant
//!   (`Disabled`/`Loopback`/`Bridge`/`Remote`), with no extra or missing rows.
//! - `Wind_RouteCatalog_Matches_Vine`: reads Wind's
//!   `../Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts` and
//!   asserts its `R1`-`R43` keys are exactly the 43 routes Vine's `ROUTES`
//!   carries.
//! - `Remote_Routes_Require_TLS_Env_And_Others_Do_Not`: with
//!   `MOUNTAIN_ENABLE_TLS` unset only `Remote` rows fail `Require_TLS` (naming
//!   the env var) and `Assert_Bind("0.0.0.0:50051")` succeeds only for
//!   `Remote`; with the env set every row passes both.
//! - `Mountain_Env_Names_Match_Vine`: reads Mountain's
//!   `../Mountain/Configuration/Source/Route/Resolution/From_Env.rs` `for Key
//!   in [...]` names and asserts they are exactly Vine's `Env*` constants
//!   (`LandRoute`, `LandProfile`, `LandShell`, `LandWorkbench`,
//!   `LandExtensionHost`, `LandTransport`, `LandCompile`).
//! - `R19_And_R23_Are_Disabled_Static_Routes`: pins R19 (static workbench, no
//!   extension host, no server) and R23 (bundled workbench + WebWorker
//!   extension host) to `Disabled_Policy` (loopback-only bind/peer, token
//!   required, TLS optional) and asserts Wind's `RouteCatalog` shapes still
//!   declare those dimensions.
//! - `Every_Profile_Resolves_Through_Env`: sets `LandProfile` to each of the 39
//!   profiles in turn (no `LandRoute`) and asserts `From_Env().Route` is the
//!   mapped preset and `Policy_From_Env()` equals `Profile_Policy(Profile)`.
//! - `VinegRPCWeb_Maps_To_Loopback_Unless_Remote`: `VinegRPCWeb` maps to
//!   `Loopback` for Tauri/Browser Static/Bundled/Sky routes, `Disabled` when
//!   the extension host disables Vine, and `Remote` only for `RemoteWeb`; the
//!   Vine policy enum keeps its four variants.
//! - `Four_Way_Route_Parity_On_Generated_Combinations`: every generated
//!   combination maps to the same policy in Vine/Cocoon and carries the
//!   `VinegRPCWeb` vocabulary/validation in Mountain and Wind.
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

#[path = "Route/Clear_Env.rs"]
mod Clear_Env;
#[path = "Route/Default_Record_Is_Sidecar_Loopback.rs"]
mod Default_Record_Is_Sidecar_Loopback;
#[path = "Route/EnvLock.rs"]
mod EnvLock;
#[path = "Route/Expected_From_Dims.rs"]
mod Expected_From_Dims;
#[path = "Route/Field.rs"]
mod Field;
#[path = "Route/Generated_Route_Table_Matches_Vine_Mirror.rs"]
mod Generated_Route_Table_Matches_Vine_Mirror;
#[path = "Route/Policy_From_Env_Reads_Route_Record.rs"]
mod Policy_From_Env_Reads_Route_Record;
#[path = "Route/Policy_Label.rs"]
mod Policy_Label;
#[path = "Route/Policies_Are_Self_Consistent.rs"]
mod Policies_Are_Self_Consistent;
#[path = "Route/Presets_Profiles_And_Overlays_Are_Preserved.rs"]
mod Presets_Profiles_And_Overlays_Are_Preserved;
#[path = "Route/Quotes.rs"]
mod Quotes;
#[path = "Route/Route_Table_Preserves_Every_Route.rs"]
mod Route_Table_Preserves_Every_Route;
#[path = "Route/Section.rs"]
mod Section;
#[path = "Route/Server_Routes_Disable_Vine.rs"]
mod Server_Routes_Disable_Vine;
#[path = "Route/Bridge_Routes_Use_Generic_Envelope.rs"]
mod Bridge_Routes_Use_Generic_Envelope;
#[path = "Route/Headless_And_Multi_Routes_Stay_Loopback.rs"]
mod Headless_And_Multi_Routes_Stay_Loopback;
#[path = "Route/Allows_Bind_And_Peer_Follow_Policy.rs"]
mod Allows_Bind_And_Peer_Follow_Policy;
#[path = "Route/Assert_Bind_Refuses_NonLoopback_And_Requires_TLS_For_Remote.rs"]
mod Assert_Bind_Refuses_NonLoopback_And_Requires_TLS_For_Remote;
#[path = "Route/LandProfile_Selects_Policy_When_LandRoute_Is_Absent.rs"]
mod LandProfile_Selects_Policy_When_LandRoute_Is_Absent;
#[path = "Route/Mountain_Route_Source_Tables_Match_Vine.rs"]
mod Mountain_Route_Source_Tables_Match_Vine;
#[path = "Route/Cocoon_RoutePolicies_Match_Vine.rs"]
mod Cocoon_RoutePolicies_Match_Vine;
#[path = "Route/Wind_RouteCatalog_Matches_Vine.rs"]
mod Wind_RouteCatalog_Matches_Vine;
#[path = "Route/Remote_Routes_Require_TLS_NonLoopback.rs"]
mod Remote_Routes_Require_TLS_NonLoopback;
#[path = "Route/Remote_Routes_Require_TLS_Env_And_Others_Do_Not.rs"]
mod Remote_Routes_Require_TLS_Env_And_Others_Do_Not;
#[path = "Route/Mountain_Env_Names_Match_Vine.rs"]
mod Mountain_Env_Names_Match_Vine;
#[path = "Route/R19_And_R23_Are_Disabled_Static_Routes.rs"]
mod R19_And_R23_Are_Disabled_Static_Routes;
#[path = "Route/Every_Profile_Resolves_Through_Env.rs"]
mod Every_Profile_Resolves_Through_Env;
#[path = "Route/VinegRPCWeb_Maps_To_Loopback_Unless_Remote.rs"]
mod VinegRPCWeb_Maps_To_Loopback_Unless_Remote;
#[path = "Route/Four_Way_Route_Parity_On_Generated_Combinations.rs"]
mod Four_Way_Route_Parity_On_Generated_Combinations;
