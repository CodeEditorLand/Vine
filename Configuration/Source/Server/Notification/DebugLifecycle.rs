//! Extension Host → `debug.addBreakpoints` / `debug.removeBreakpoints` /
//! `debug.consoleAppend` notifications.
//! Fans on `sky://debug/<suffix>` so the Sky-side debug view picks up
//! breakpoint changes and console output from the extension's
//! `vscode.debug.*` surface.
//! For breakpoint mutations specifically, also fans back to Extension Host so
//! `vscode.debug.onDidChangeBreakpoints` subscribers in OTHER extensions
//! observe the change. Without this round-trip, only the extension that
//! called `addBreakpoints`/`removeBreakpoints` knows about its own write.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `debug.addBreakpoints` / `debug.removeBreakpoints` /
/// `debug.consoleAppend` notifications. Fans on `sky://debug/<suffix>` so the
/// Sky-side debug view picks up breakpoint changes and console output from the
/// extension's `vscode.debug.*` surface. For breakpoint mutations specifically,
/// also fans back to so `vscode.debug.onDidChangeBreakpoints` subscribers in
/// OTHER extensions observe the change. Without this round-trip, only the
/// extension that called `addBreakpoints`/`removeBreakpoints` knows about its
/// own write..
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) {
	let EventName = format!("sky://debug/{}", &MethodName["debug.".len()..]);

	Host.EmitToRenderer(&EventName, Parameter.clone());

	if MethodName == "debug.addBreakpoints"
		|| MethodName == "debug.removeBreakpoints"
	{
		let Added:Vec<Value> = if MethodName == "debug.addBreakpoints" {
			T!(Parameter |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		let Removed:Vec<Value> = if MethodName == "debug.removeBreakpoints" {
			T!(Parameter |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		dev_log!(
			"grpc",
			"[DebugLifecycle] fan-back {} added={} removed={}",
			MethodName,
			Added.len(),
			Removed.len()
		);

		Host.IPCProvider().SendNotification(
			"cocoon-main",
			"$onDidChangeBreakpoints",
			json!({
				"added": Added,
				"removed": Removed,
				"changed": [],
			}),
		);
	}
}
