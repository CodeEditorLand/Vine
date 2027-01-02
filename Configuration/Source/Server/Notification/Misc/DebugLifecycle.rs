//! # Vine::Server::Notification::Actions::Misc::DebugLifecycle: `debug.*` notifications
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>)`: emits `sky://debug/<suffix>` with
//!   `Parameter` unchanged, where `<suffix>` is `MethodName` after `debug.`. A
//!   `MethodName` without the `debug.` prefix is ignored (no emit, no fan-back)
//!   instead of slicing at a fixed offset.
//! - For `debug.addBreakpoints` / `debug.removeBreakpoints` it also sends
//!   `$onDidChangeBreakpoints` to the `cocoon-main` sidecar through
//!   `Common::Workbench::IPC::Provider::IPCProviderTrait::SendNotificationToSideCar`
//!   with the added or removed breakpoints, so other extensions' subscribers
//!   observe the change.
//! - `MUST` default a missing breakpoint list to empty.
//!
//! ## Limits
//!
//! - Only the `debug.` prefix is validated: a non-`debug.` name is dropped
//!   silently, and suffixes are not checked against the fixed debug set (the
//!   Mountain dispatcher already allowlists them).
//!
//! Because: without the fan-back, only the extension that called
//! `addBreakpoints`/`removeBreakpoints` knows about its own write.

/// Handle `debug.addBreakpoints` / `debug.removeBreakpoints` /
/// `debug.consoleAppend`, fanning on `sky://debug/<suffix>` so the Sky-side
/// debug view picks up breakpoint changes and console output.
///
/// For breakpoint mutations it also fans back on `cocoon-main` so
/// `vscode.debug.onDidChangeBreakpoints` subscribers in other extensions
/// observe the change.
pub async fn Fn(Host: &dyn VineHost, MethodName: &str, Parameter: &Value) {
	let Some(Suffix) = MethodName.strip_prefix("debug.") else {
		return;
	};

	Host.EmitToRenderer(&format!("sky://debug/{}", Suffix), Parameter.clone());

	if MethodName == "debug.addBreakpoints"
		|| MethodName == "debug.removeBreakpoints"
	{
		let Added: Vec<Value> = if MethodName == "debug.addBreakpoints" {
			V!(Parameter |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		let Removed: Vec<Value> = if MethodName == "debug.removeBreakpoints" {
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

		if let Err(Error) = Host
			.IPCProvider()
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				"$onDidChangeBreakpoints".to_string(),
				json!({
					"added": Added,
					"changed": [],
					"removed": Removed,
				}),
			)
			.await
		{
			dev_log!(
				"grpc",
				"[DebugLifecycle] breakpoint fan-back failed: {:?}",
				Error
			);
		}
	}
}

use serde_json::{Value, json};
use Common::Workbench::IPC::Provider::IPCProviderTrait as _;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
