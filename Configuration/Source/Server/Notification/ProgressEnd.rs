//! Extension Host `progress.end` notification. Fires once per
//! `vscode.window.withProgress(...)` call when the task settles.
//! Forwarded onto `sky://notification/progress-end`.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::Host::VineHost;

/// Handles : `progress.end` Fires once per `vscode.window.withProgress(...)`
/// call when the task settles. Forwarded onto
/// `sky://notification/progress-end`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Handle = T!(Texted(Parameter, "handle", ""));

	Host.EmitToRenderer(
		"sky://notification/progress-end",
		json!({ "id": Handle }),
	);
}
