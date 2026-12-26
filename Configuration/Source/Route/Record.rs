//! # Vine::Route::Record: one resolved route record
//!
//! ## Contract
//!
//! - `Struct`: one resolved route (`Route`, `Shell`, `Workbench`,
//!   `ExtensionHost`, `Transport`, `Compile`).
//!
//! ## Limits
//!
//! - A data shape only; `From_Env::Fn` fills it.

/// One resolved route record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Route name (`Server`, `Sidecar`, `IPC`, `Remote`, `NodeBridge`, ...).
	pub Route:String,

	/// Shell dimension (`Tauri`, `Browser`, `Node`, `Electron`).
	pub Shell:String,

	/// Workbench dimension (`Server`, `Static`, `Bundled`, `Sky`,
	/// `RemoteWeb`).
	pub Workbench:String,

	/// Extension-host dimension (`ServerNode`, `CocoonNode`, `GroveWASM`,
	/// `WebWorker`, `None`).
	pub ExtensionHost:String,

	/// Transport dimension (`ServerWS`, `TauriIPC`, `TauriChannel`,
	/// `TauriEvents`, `Bridge`, `WsDirect`).
	pub Transport:String,

	/// Compile flavours (`Server`, `Static`, `ExtensionHost`, `IPC`).
	pub Compile:Vec<String>,
}
