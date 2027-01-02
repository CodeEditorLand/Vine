//! # Vine::Route::Environment::Record: one resolved route record
//!
//! ## Contract
//!
//! - `RouteRecordRow`: one resolved route (`Route`, `Shell`, `Workbench`,
//!   `ExtensionHost`, `Transport`, `Compile`).
//!
//! ## Limits
//!
//! - A data shape only; `Route::Environment::EnvRead::From_Env::Fn` fills it.
//! - Classification: resolved route dimension record (value shape); Container
//!   row conversion tracked as follow-up (RouteRecordKind/RouteRecordRow).

/// Body of one resolved route record Container row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteRecordBody {
	/// Route name (`Server`, `Sidecar`, `IPC`, `Remote`, `NodeBridge`, ...).
	pub Route: String,

	/// Shell dimension (`Tauri`, `Browser`, `Node`, `Electron`).
	pub Shell: String,

	/// Workbench dimension (`Server`, `Static`, `Bundled`, `Sky`,
	/// `RemoteWeb`).
	pub Workbench: String,

	/// Extension-host dimension (`ServerNode`, `CocoonNode`, `GroveWASM`,
	/// `WebWorker`, `None`).
	pub ExtensionHost: String,

	/// Transport dimension (`ServerWS`, `TauriIPC`, `TauriChannel`,
	/// `TauriEvents`, `Bridge`, `WsDirect`).
	pub Transport: String,

	/// Compile flavours (`Server`, `Static`, `ExtensionHost`, `IPC`).
	pub Compile: Vec<String>,
}

// Kind subject for one resolved route record.
// Kind subject for one route record row.
Common::Define_Notice_Kind!(
	RouteRecordKind,
	"VineRouteRecord",
	RouteRecordBody,
	Columns = [
		"Route",
		"Shell",
		"Workbench",
		"ExtensionHost",
		"Transport",
		"Compile"
	]
);

/// Canonical Container row for one resolved route record.
pub type RouteRecordRow = Common::Notice::Container<RouteRecordKind>;
