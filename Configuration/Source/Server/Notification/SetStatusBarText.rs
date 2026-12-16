//! Extension Host → `setStatusBarText` notification.
//! Pure text-only fast path for `vscode.window.setStatusBarMessage(...)`.
//! Distinct from the typed `statusBar.update` notification (which carries
//! colour/tooltip/command fields). Forwards onto `sky://statusbar/set-entry`.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `setStatusBarText` Pure text-only fast path for
/// `vscode.window.setStatusBarMessage(...)`. Distinct from the typed
/// `statusBar.update` notification (which carries colour/tooltip/command
/// fields). Forwards onto `sky://statusbar/set-entry`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let ID = T!(Texted(Parameter, "id", ""));

	let Text = T!(Texted(Parameter, "text", ""));

	let Tooltip = T!(Texted(Parameter, "tooltip", ""));

	Host.EmitToRenderer(
		"sky://statusbar/set-entry",
		json!({
			"id": ID,
			"text": Text,
			"tooltip": Tooltip,
		}),
	);

	dev_log!("grpc", "[StatusBar] set-text id={} len={}", ID, Text.len());
}
