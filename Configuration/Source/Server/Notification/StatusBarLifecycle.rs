//! # Vine::Server::Notification::StatusBarLifecycle: `statusBar.update`/`dispose`
//!
//! ## What this is
//!
//! Handles the extension host `statusBar.update` / `statusBar.dispose`
//! notifications, deriving the Sky event name from the wire method suffix and
//! emitting on `sky://statusbar/<suffix>` (canonical prefix, no hyphen).
//!
//! ## What it refuses
//!
//! - Nothing locally: the method suffix is forwarded verbatim; the Sky shim
//!   owns handling unknown suffixes.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : → `statusBar.update` / `statusBar.dispose` notifications. Derives
/// the Sky event name from the wire method suffix and emits on
/// `sky://statusbar/<suffix>`. Canonical prefix is `sky://statusbar/` (no
/// hyphen) to match every other emit site in the statusbar group..
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) {

	let EventName =
		format!("sky://statusbar/{}", &MethodName["statusBar.".len()..]);

	dev_log!("grpc", "[StatusBarLifecycle] emit {}", EventName);

	Host.EmitToRenderer(&EventName, Parameter.clone());
}
