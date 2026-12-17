//! # Vine::Server::Notification::DebugLifecycle: `debug.*` notifications
//!
//! ## What this is
//!
//! Handles `debug.addBreakpoints` / `debug.removeBreakpoints` /
//! `debug.consoleAppend`, fanning on `sky://debug/<suffix>`; breakpoint
//! mutations also fan back to the Extension Host so other extensions'
//! `onDidChangeBreakpoints` subscribers observe the change.
//!
//! ## What it refuses
//!
//! - Nothing locally: a missing breakpoint list defaults to empty.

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
			V!(Parameter |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		let Removed:Vec<Value> = if MethodName == "debug.removeBreakpoints" {
			V!(Parameter |> Key("breakpoints") |> Listed |> Clone |> Default)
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
