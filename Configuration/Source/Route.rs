//! # Vine::Route: route-aware gRPC transport and security policy
//!
//! ## Contract
//!
//! - `EnvRoute`/`EnvShell`/`EnvWorkbench`/`EnvExtensionHost`/`EnvTransport`/
//!   `EnvCompile`: the flat environment names of the single Route record
//!   (`LandRoute`, `LandShell`, `LandWorkbench`, `LandExtensionHost`,
//!   `LandTransport`, `LandCompile`).
//! - `Record`: one resolved route (`Route`, `Shell`, `Workbench`,
//!   `ExtensionHost`, `Transport`, `Compile`).
//! - `From_Env() -> Record`: reads the environment with the Sidecar defaults
//!   (`Route=Sidecar`, `Shell=Tauri`, `Workbench=Static`,
//!   `ExtensionHost=CocoonNode`, `Transport=TauriIPC`,
//!   `Compile=[Static, ExtensionHost]`).
//! - `Transport`: `Disabled` (Vine gRPC is not in the route path),
//!   `Loopback` (gRPC over loopback: Sidecar/IPC/static/embedded/headless/
//!   multi-window/workspace/host/portable/offline/hot-reload/smoke),
//!   `Bridge` (generic `ProcessCocoonRequest` envelope hop, R24 NodeBridge),
//!   `Remote` (non-loopback gRPC, R12/R20/R28/R38).
//! - `Tls`: `Optional` or `Required`.
//! - `Policy`: `Transport`, `RequireToken`, `Tls`, `LoopbackOnly`.
//! - `ROUTES`: mapping table for every named route in the route matrix
//!   (R1-R43) and the route profile names (`Server`, `Static`, `Sidecar`,
//!   `IPC`, `Remote`, `NodeBridge`, `RustParent`, `Headless`, `MultiWindow`,
//!   `MultiWorkspace`, `MultiHost`, `Embedded`, `Minimal`, `Portable`,
//!   `Offline`, `HotReload`, `Smoke`, `Worker`, `WebWorker`, `GroveWasm`,
//!   `InProcess`); every configuration is preserved as a row, none deleted.
//! - `Policy_Of(Record) -> Policy`: the named `Route` row first, else
//!   dimension inference (`Workbench=Server` or `ExtensionHost=None|WebWorker|
//!   GroveWasm` => `Disabled`; `Workbench=RemoteWeb` => `Remote`;
//!   `Transport=Bridge` => `Bridge`; else `Loopback`).
//! - `Policy_From_Env() -> Policy`.
//! - `Allows_Bind(Policy, IpAddr) -> bool` and `Allows_Peer(Policy, IpAddr) ->
//!   bool`: loopback addresses always; non-loopback only for a `Remote`
//!   policy with `Tls=Required`.
//! - `Assert_Bind(Address, ServerName, Policy) -> Result<(), VineError>`:
//!   refuses a non-loopback bind unless the policy allows remote, and refuses a
//!   `Remote` policy while TLS is disabled in the environment.
//! - `Require_TLS(Policy) -> Result<(), VineError>`: refuses a `Tls=Required`
//!   policy while TLS is disabled (clients call it before a plaintext connect).
//!
//! ## Limits
//!
//! - Consumes the route record from the environment; it does not resolve
//!   profiles or overlays (Maintain `Build::Variant` and the Route owner do).
//! - Selects the runtime transport/security policy only; it does not change
//!   which Cargo features compile.
//! - `Disabled` is advisory: a consumer that still starts Vine in that route
//!   gets the loopback + token policy when it binds.

use std::net::IpAddr;

use crate::Error::VineError;

/// Environment variable naming the route (`Server`, `Sidecar`, `IPC`, ...).
pub const EnvRoute:&str = "LandRoute";

/// Environment variable naming the shell dimension.
pub const EnvShell:&str = "LandShell";

/// Environment variable naming the workbench dimension.
pub const EnvWorkbench:&str = "LandWorkbench";

/// Environment variable naming the extension-host dimension.
pub const EnvExtensionHost:&str = "LandExtensionHost";

/// Environment variable naming the renderer transport dimension.
pub const EnvTransport:&str = "LandTransport";

/// Environment variable naming the compile flavours (comma-separated).
pub const EnvCompile:&str = "LandCompile";

/// Default route when the environment names none.
pub const DefaultRoute:&str = "Sidecar";

/// One resolved route record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	/// Route name (`Server`, `Sidecar`, `IPC`, `Remote`, `NodeBridge`, ...).
	pub Route:String,

	/// Shell dimension (`Tauri`, `Browser`, `Node`, `Electron`).
	pub Shell:String,

	/// Workbench dimension (`Server`, `Static`, `Bundled`, `Sky`, `RemoteWeb`).
	pub Workbench:String,

	/// Extension-host dimension (`ServerNode`, `CocoonNode`, `GroveWasm`,
	/// `WebWorker`, `None`).
	pub ExtensionHost:String,

	/// Transport dimension (`ServerWS`, `TauriIPC`, `TauriChannel`,
	/// `TauriEvents`, `Bridge`, `WsDirect`).
	pub Transport:String,

	/// Compile flavours (`Server`, `Static`, `ExtensionHost`, `IPC`).
	pub Compile:Vec<String>,
}

/// How Vine's gRPC layer participates in a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
	/// Vine gRPC is not in the route path.
	Disabled,

	/// gRPC over loopback (token required, TLS optional).
	Loopback,

	/// Generic envelope hop to Mountain (R24 NodeBridge).
	Bridge,

	/// Non-loopback gRPC (token + TLS required).
	Remote,
}

/// Whether TLS is optional or mandatory for the route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tls {
	/// TLS is used when `MOUNTAIN_ENABLE_TLS` enables it.
	Optional,

	/// TLS must be enabled; a plaintext server/client is refused.
	Required,
}

/// Resolved Vine transport and security policy for one route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Vine transport mode.
	pub Transport:Transport,

	/// Whether a session token is required on every request.
	pub RequireToken:bool,

	/// TLS requirement.
	pub Tls:Tls,

	/// Whether binds and peers must be loopback addresses.
	pub LoopbackOnly:bool,
}

/// Loopback policy: token required, TLS optional, loopback only.
pub const Loopback_Policy:Policy = Policy {
	Transport:Transport::Loopback,
	RequireToken:true,
	Tls:Tls::Optional,
	LoopbackOnly:true,
};

/// Bridge policy: generic envelope hop on loopback.
pub const Bridge_Policy:Policy = Policy {
	Transport:Transport::Bridge,
	RequireToken:true,
	Tls:Tls::Optional,
	LoopbackOnly:true,
};

/// Remote policy: non-loopback gRPC with token and TLS required.
pub const Remote_Policy:Policy = Policy {
	Transport:Transport::Remote,
	RequireToken:true,
	Tls:Tls::Required,
	LoopbackOnly:false,
};

/// Disabled policy: Vine gRPC is not in the route path.
pub const Disabled_Policy:Policy = Policy {
	Transport:Transport::Disabled,
	RequireToken:true,
	Tls:Tls::Optional,
	LoopbackOnly:true,
};

/// Every named route and its policy row. Preserves all R1-R43 routes and the
/// profile names; none is deleted.
pub const ROUTES:&[(&str, Policy)] = &[
	// R1/R2: pure Node server and Tauri + node server (ServerWS, no Vine).
	("R1", Disabled_Policy),
	("R2", Disabled_Policy),
	// R3: Tauri + static workbench + Cocoon node ext host.
	("R3", Loopback_Policy),
	// R4: static workbench, no extension host.
	("R4", Disabled_Policy),
	// R5: Tauri IPC route.
	("R5", Loopback_Policy),
	// R6: WASM extension host.
	("R6", Disabled_Policy),
	// R7: legacy Electron.
	("R7", Loopback_Policy),
	// R8: browser with Sky shell.
	("R8", Loopback_Policy),
	// R9: Cocoon in-process.
	("R9", Loopback_Policy),
	// R10: WebWorker extension host.
	("R10", Disabled_Policy),
	// R11: local server proxied through Mountain (ServerWS).
	("R11", Disabled_Policy),
	// R12: remote vscode-server.
	("R12", Remote_Policy),
	// R13: node server + Sky shell.
	("R13", Disabled_Policy),
	// R14: bundled workbench + Cocoon child + TauriIPC + IPC compile.
	("R14", Loopback_Policy),
	// R15: browser + standalone Cocoon over WebSocket.
	("R15", Disabled_Policy),
	// R16: multi-host extension hosts.
	("R16", Loopback_Policy),
	// R17: server extension host + Tauri renderer transport.
	("R17", Disabled_Policy),
	// R18: Grove WASM in webview/worker.
	("R18", Disabled_Policy),
	// R19: static workbench, no ext host, no server.
	("R19", Disabled_Policy),
	// R20: remote/tunnel.
	("R20", Remote_Policy),
	// R21-R23: WebWorker routes.
	("R21", Disabled_Policy),
	("R22", Disabled_Policy),
	("R23", Disabled_Policy),
	// R24: Cocoon <-> Mountain hop, NodeBridge (Bridge) and Rust parent.
	("R24", Bridge_Policy),
	("R24-NodeBridge", Bridge_Policy),
	("R24-RustParent", Loopback_Policy),
	// R25: legacy TauriEvents bridge.
	("R25", Loopback_Policy),
	// R26: TauriChannel transport.
	("R26", Loopback_Policy),
	// R27: server proxied.
	("R27", Disabled_Policy),
	// R28: remote extension host.
	("R28", Remote_Policy),
	// R29: server + external browser.
	("R29", Disabled_Policy),
	// R30/R31: embedded and minimal embedded.
	("R30", Loopback_Policy),
	("R31", Loopback_Policy),
	// R32: Cocoon in-process.
	("R32", Loopback_Policy),
	// R33/R34: headless ext host and headless worker.
	("R33", Loopback_Policy),
	("R34", Disabled_Policy),
	// R35-R37: multi-window, multi-workspace, multi-host.
	("R35", Loopback_Policy),
	("R36", Loopback_Policy),
	("R37", Loopback_Policy),
	// R38: remote tunnel.
	("R38", Remote_Policy),
	// R39-R43: portable, offline/PWA, hot reload, smoke, minimal shell.
	("R39", Loopback_Policy),
	("R40", Loopback_Policy),
	("R41", Loopback_Policy),
	("R42", Loopback_Policy),
	("R43", Disabled_Policy),
	// Route profile names.
	("Server", Disabled_Policy),
	("Static", Disabled_Policy),
	("Sidecar", Loopback_Policy),
	("IPC", Loopback_Policy),
	("Remote", Remote_Policy),
	("NodeBridge", Bridge_Policy),
	("RustParent", Loopback_Policy),
	("Headless", Loopback_Policy),
	("MultiWindow", Loopback_Policy),
	("MultiWorkspace", Loopback_Policy),
	("MultiHost", Loopback_Policy),
	("Embedded", Loopback_Policy),
	("Minimal", Disabled_Policy),
	("Portable", Loopback_Policy),
	("Offline", Loopback_Policy),
	("HotReload", Loopback_Policy),
	("Smoke", Loopback_Policy),
	("Worker", Disabled_Policy),
	("WebWorker", Disabled_Policy),
	("GroveWasm", Disabled_Policy),
	("InProcess", Loopback_Policy),
];

/// Reads one environment value, trimmed, or `Fallback` when absent or empty.
fn Env_Value(Name:&str, Fallback:&str) -> String {
	match std::env::var(Name) {
		Ok(Value) if !Value.trim().is_empty() => Value.trim().to_string(),

		_ => Fallback.to_string(),
	}
}

/// Reads the route record from the environment with the Sidecar defaults.
pub fn From_Env() -> Record {
	let Compile = Env_Value(EnvCompile, "Static,ExtensionHost");

	Record {
		Route:Env_Value(EnvRoute, DefaultRoute),

		Shell:Env_Value(EnvShell, "Tauri"),

		Workbench:Env_Value(EnvWorkbench, "Static"),

		ExtensionHost:Env_Value(EnvExtensionHost, "CocoonNode"),

		Transport:Env_Value(EnvTransport, "TauriIPC"),

		Compile:Compile
			.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(str::to_string)
			.collect(),
	}
}

/// Resolves the Vine policy for one route record.
pub fn Policy_Of(Record:&Record) -> Policy {
	if let Some((_, Policy)) =
		ROUTES.iter().find(|(Name, _)| *Name == Record.Route.as_str())
	{
		return *Policy;
	}

	if Record.Workbench == "Server"
		|| matches!(
			Record.ExtensionHost.as_str(),
			"None" | "WebWorker" | "GroveWasm"
		)
	{
		return Disabled_Policy;
	}

	if Record.Workbench == "RemoteWeb" {
		return Remote_Policy;
	}

	if Record.Transport == "Bridge" {
		return Bridge_Policy;
	}

	Loopback_Policy
}

/// Resolves the Vine policy from the environment.
pub fn Policy_From_Env() -> Policy {
	Policy_Of(&From_Env())
}

/// Whether `Address` may be bound under `Policy`.
pub fn Allows_Bind(Policy:&Policy, Address:IpAddr) -> bool {
	if Address.is_loopback() {
		return true;
	}

	Policy.Transport == Transport::Remote
		&& Policy.Tls == Tls::Required
		&& !Policy.LoopbackOnly
}

/// Whether `Address` may connect under `Policy`.
pub fn Allows_Peer(Policy:&Policy, Address:IpAddr) -> bool {
	Allows_Bind(Policy, Address)
}

/// Refuses a bind address the policy does not allow.
///
/// # Errors
///
/// Returns `VineError::InvalidMessageFormat` for a refused address or
/// `VineError::RPCError` when a `Remote` policy has TLS disabled.
pub fn Assert_Bind(
	Address:std::net::SocketAddr,

	ServerName:&str,

	Policy:&Policy,
) -> Result<(), VineError> {
	if !Allows_Bind(Policy, Address.ip()) {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} may only bind a loopback address on this route, got {}",
			ServerName, Address
		)));
	}

	Require_TLS(Policy)
}

/// Refuses a `Tls=Required` policy while TLS is disabled in the environment.
///
/// # Errors
///
/// Returns `VineError::RPCError` naming `MOUNTAIN_ENABLE_TLS` when TLS is
/// required but not enabled.
pub fn Require_TLS(Policy:&Policy) -> Result<(), VineError> {
	if Policy.Tls == Tls::Required && !crate::Security::TLSEnabled() {
		return Err(VineError::RPCError(format!(
			"route transport {:?} requires TLS; set {} to enable it",
			Policy.Transport,
			crate::Security::EnableTLSEnv
		)));
	}

	Ok(())
}

/// The policy row for a named route, if the table declares one.
pub fn Policy_By_Name(Name:&str) -> Option<Policy> {
	ROUTES
		.iter()
		.find(|(Each, _)| *Each == Name)
		.map(|(_, Policy)| *Policy)
}
