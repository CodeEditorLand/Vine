//! # Vine::Route: route-aware gRPC transport and security policy
//!
//! ## Contract
//!
//! - `Common::Domain::Route::Environment::{Route,Profile,Shell,Workbench,ExtensionHost,Transport,Compile}`
//!   constants (and `Default`): the flat environment names of the single Route
//!   record (`LandRoute`, `LandProfile`, `LandShell`, ...).
//! - `Route::Environment::Record::RouteRecordRow`: one resolved route (`Route`, `Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport`, `Compile`).
//! - `Route::Environment::EnvRead::From_Env::Fn() -> Route::Environment::Record::RouteRecordRow`: reads `LandRoute`
//!   (preset) or `LandProfile` (profile mapped through `Route::Environment::Table::Profiles::Const`
//!   onto its preset) with the Sidecar defaults (`Route=Sidecar`,
//!   `Shell=Tauri`, `Workbench=Static`, `ExtensionHost=CocoonNode`,
//!   `Transport=TauriIPC`, `Compile=[Static, ExtensionHost]`).
//! - `Route::Security::Transport::RouteTransport`: `Disabled` (Vine gRPC is not in the route
//!   path), `Loopback` (gRPC over loopback:
//!   Sidecar/IPC/static/embedded/headless/
//!   multi-window/workspace/host/portable/offline/hot-reload/smoke), `Bridge`
//!   (generic `ProcessCocoonRequest` envelope hop, R24 NodeBridge), `Remote`
//!   (non-loopback gRPC, R12/R20/R28/R38).
//! - `Route::Security::TLS::RouteTLS`: `Optional` or `Required`.
//! - `Route::Security::Policy::RoutePolicy`: `Transport`, `RequireToken`, `TLS`, `LoopbackOnly`.
//! - `Route::Environment::Table::Routes::Const`: mapping table for every named route in the route
//!   matrix (R1-R50), the canonical Mountain presets (`Bundled`, `Electron`,
//!   `Embedded`, `Grove`, `GroveWeb`, `Headless`, `HeadlessWorker`, `IPC`,
//!   `Minimal`, `Remote`, `Server`, `ServerBrowser`, `ServerNode`, `Sidecar`,
//!   `Sky`, `Static`, `Worker`, `WorkerBrowser`) and the route profile names
//!   (`Static`, `IPC`, `NodeBridge`, `RustParent`, `MultiWindow`,
//!   `MultiWorkspace`, `MultiHost`, `Portable`, `Offline`, `HotReload`,
//!   `Smoke`, `WebWorker`, `GroveWASM`, `InProcess`, `VinegRPC`, `VinegRPCWeb`,
//!   `SkyVinegRPCWeb`, `BundledVinegRPCWeb`, `WorkerVinegRPCWeb`); every
//!   configuration is preserved as a row, none deleted.
//! - `Route::Environment::Table::Profiles::Const` and `Route::Environment::Table::Overlays::Const`: the build profile
//!   and `.env.Land.*` overlay tables borrowing the canonical Route record (47
//!   profiles, 18 overlays with flavor/tier deltas);
//!   `Route::Security::PolicyResolve::Profile_Policy::Fn` and
//!   `Route::Security::PolicyResolve::Overlay_Policy::Fn` map them onto Vine policies, tier-only
//!   overlays return `None` (route unchanged).
//! - `Route::Security::PolicyResolve::Policy_Of::Fn(Route::Environment::Record::RouteRecordRow) ->
//!   Route::Security::Policy::RoutePolicy`: the named `Route` row first, else dimension
//!   inference (`Workbench=Server` or
//!   `ExtensionHost=None|WebWorker|ExtensionHostWorker|GroveWASM` =>
//!   `Disabled`; `Workbench=RemoteWeb` => `Remote`; `Transport=Bridge` =>
//!   `Bridge`; else `Loopback`).
//! - `Route::Security::PolicyResolve::Policy_From_Env::Fn() -> Route::Security::Policy::RoutePolicy`.
//! - `Route::Security::Guard::Allows_Bind::Fn(Route::Security::Policy::RoutePolicy, IpAddr) -> bool` and
//!   `Route::Security::Guard::Allows_Peer::Fn(Route::Security::Policy::RoutePolicy, IpAddr) -> bool`: loopback
//!   addresses always; non-loopback only for a `Remote` policy with
//!   `TLS=Required`. `Allows_Peer` gates
//!   `Server::Security::SessionInterceptor::SecuritySessionInterceptor` peer
//!   admission.
//! - `Route::Security::Guard::Assert_Bind::Fn(Address, ServerName, Route::Security::Policy::RoutePolicy) ->
//!   Result<(), VineError>`: refuses a non-loopback bind unless the policy
//!   allows remote, and refuses a `Remote` policy while TLS is disabled in the
//!   environment; used by `Server::SpawnBindTask::Bind::Fn`.
//! - `Route::Security::Guard::Require_TLS::Fn(Route::Security::Policy::RoutePolicy) -> Result<(), VineError>`:
//!   refuses a `TLS=Required` policy while TLS is disabled (clients call it
//!   before a plaintext connect).
//!
//! ## Limits
//!
//! - Consumes the route record from the environment; it does not resolve
//!   profiles or overlays (Maintain `Build::Variant` and the Route owner do).
//! - Selects the runtime transport/security policy only; it does not change
//!   which Cargo features compile.
//! - `Disabled` is advisory: a consumer that still starts Vine in that route
//!   gets the loopback + token policy when it binds.
//!
//! ## Categories
//!
//! - `Environment` groups `Env`, `EnvRead`, `Record` and `Table`.
//! - `Security` groups `Guard`, `Policy`, `PolicyResolve`, `TLS` and
//!   `Transport`.
//!
//! Children are reached path-qualified as `Route::Environment::<Child>` and
//! `Route::Security::<Child>`; no re-export barrel is kept.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Environment;

pub mod Security;
