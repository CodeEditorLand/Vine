//! # Vine::Route::Table::Routes: every named route and its policy
//!
//! ## Contract
//!
//! - `Const: &[(&str, Policy::Struct)]`: every named route and its policy row.
//!   Preserves all R1-R43 routes and the profile names; none is deleted.
//!
//! ## Limits
//!
//! - A hand-preserved mirror of the canonical Route matrix; no row is deleted.

/// Every named route and its policy row. Preserves all R1-R43 routes and the
/// profile names; none is deleted.
pub const Const:&[(&str, Policy::Struct)] = &[
	// R1/R2: pure Node server and Tauri + node server (ServerWS, no Vine).
	("R1", Policy::DisabledPolicy::Const),

	("R2", Policy::DisabledPolicy::Const),

	// R3: Tauri + static workbench + Cocoon node ext host.
	("R3", Policy::LoopbackPolicy::Const),

	// R4: static workbench, no extension host.
	("R4", Policy::DisabledPolicy::Const),

	// R5: Tauri IPC route.
	("R5", Policy::LoopbackPolicy::Const),

	// R6: WASM extension host.
	("R6", Policy::DisabledPolicy::Const),

	// R7: Electron shell (preserved route; not a build target).
	("R7", Policy::LoopbackPolicy::Const),

	// R8: browser with Sky shell.
	("R8", Policy::LoopbackPolicy::Const),

	// R9: Cocoon in-process.
	("R9", Policy::LoopbackPolicy::Const),

	// R10: WebWorker extension host.
	("R10", Policy::DisabledPolicy::Const),

	// R11: local server proxied through Mountain (ServerWS).
	("R11", Policy::DisabledPolicy::Const),

	// R12: remote vscode-server.
	("R12", Policy::RemotePolicy::Const),

	// R13: node server + Sky shell.
	("R13", Policy::DisabledPolicy::Const),

	// R14: bundled workbench + Cocoon child + TauriIPC + IPC compile.
	("R14", Policy::LoopbackPolicy::Const),

	// R15: browser + standalone Cocoon over WebSocket.
	("R15", Policy::DisabledPolicy::Const),

	// R16: multi-host extension hosts.
	("R16", Policy::LoopbackPolicy::Const),

	// R17: server extension host + Tauri renderer transport.
	("R17", Policy::DisabledPolicy::Const),

	// R18: Grove WASM in webview/worker.
	("R18", Policy::DisabledPolicy::Const),

	// R19: static workbench, no ext host, no server.
	("R19", Policy::DisabledPolicy::Const),

	// R20: remote/tunnel.
	("R20", Policy::RemotePolicy::Const),

	// R21-R23: WebWorker routes.
	("R21", Policy::DisabledPolicy::Const),

	("R22", Policy::DisabledPolicy::Const),

	("R23", Policy::DisabledPolicy::Const),

	// R24: Cocoon <-> Mountain hop, NodeBridge (Bridge) and Rust parent.
	("R24", Policy::BridgePolicy::Const),

	("R24-NodeBridge", Policy::BridgePolicy::Const),

	("R24-RustParent", Policy::LoopbackPolicy::Const),

	// R25: TauriEvents bridge (preserved route).
	("R25", Policy::LoopbackPolicy::Const),

	// R26: TauriChannel transport.
	("R26", Policy::LoopbackPolicy::Const),

	// R27: server proxied.
	("R27", Policy::DisabledPolicy::Const),

	// R28: remote extension host.
	("R28", Policy::RemotePolicy::Const),

	// R29: server + external browser.
	("R29", Policy::DisabledPolicy::Const),

	// R30/R31: embedded and minimal embedded.
	("R30", Policy::LoopbackPolicy::Const),

	("R31", Policy::LoopbackPolicy::Const),

	// R32: Cocoon in-process.
	("R32", Policy::LoopbackPolicy::Const),

	// R33/R34: headless ext host and headless worker.
	("R33", Policy::LoopbackPolicy::Const),

	("R34", Policy::DisabledPolicy::Const),

	// R35-R37: multi-window, multi-workspace, multi-host.
	("R35", Policy::LoopbackPolicy::Const),

	("R36", Policy::LoopbackPolicy::Const),

	("R37", Policy::LoopbackPolicy::Const),

	// R38: remote tunnel.
	("R38", Policy::RemotePolicy::Const),

	// R39-R43: portable, offline/PWA, hot reload, smoke, minimal shell.
	("R39", Policy::LoopbackPolicy::Const),

	("R40", Policy::LoopbackPolicy::Const),

	("R41", Policy::LoopbackPolicy::Const),

	("R42", Policy::LoopbackPolicy::Const),

	("R43", Policy::DisabledPolicy::Const),

	// Route profile names and canonical Mountain presets.
	("Server", Policy::DisabledPolicy::Const),

	("ServerBrowser", Policy::DisabledPolicy::Const),

	("ServerNode", Policy::DisabledPolicy::Const),

	("Static", Policy::DisabledPolicy::Const),

	("Sidecar", Policy::LoopbackPolicy::Const),

	("Sky", Policy::LoopbackPolicy::Const),

	("Bundled", Policy::LoopbackPolicy::Const),

	("Embedded", Policy::LoopbackPolicy::Const),

	("Electron", Policy::LoopbackPolicy::Const),

	("Grove", Policy::DisabledPolicy::Const),

	("GroveWeb", Policy::DisabledPolicy::Const),

	("IPC", Policy::LoopbackPolicy::Const),

	("Minimal", Policy::DisabledPolicy::Const),

	("Worker", Policy::DisabledPolicy::Const),

	("WorkerBrowser", Policy::DisabledPolicy::Const),

	("VineGRPC", Policy::LoopbackPolicy::Const),

	("VineGRPCWeb", Policy::LoopbackPolicy::Const),

	("SkyVineGRPCWeb", Policy::LoopbackPolicy::Const),

	("BundledVineGRPCWeb", Policy::LoopbackPolicy::Const),

	("WorkerVineGRPCWeb", Policy::DisabledPolicy::Const),

	("Remote", Policy::RemotePolicy::Const),

	("NodeBridge", Policy::BridgePolicy::Const),

	("RustParent", Policy::LoopbackPolicy::Const),

	("Headless", Policy::LoopbackPolicy::Const),

	("HeadlessWorker", Policy::DisabledPolicy::Const),

	("MultiWindow", Policy::LoopbackPolicy::Const),

	("MultiWorkspace", Policy::LoopbackPolicy::Const),

	("MultiHost", Policy::LoopbackPolicy::Const),

	("Portable", Policy::LoopbackPolicy::Const),

	("Offline", Policy::LoopbackPolicy::Const),

	("HotReload", Policy::LoopbackPolicy::Const),

	("Smoke", Policy::LoopbackPolicy::Const),

	("WebWorker", Policy::DisabledPolicy::Const),

	("GroveWASM", Policy::DisabledPolicy::Const),

	("InProcess", Policy::LoopbackPolicy::Const),
];

use super::super::super::Security::Policy;
