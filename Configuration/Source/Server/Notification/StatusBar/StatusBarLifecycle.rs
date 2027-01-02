//! # Vine::Server::Notification::UI::StatusBar::StatusBarLifecycle: `statusBar.update`/`dispose`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>)`: strips the `statusBar.` prefix
//!   from `MethodName`, logs, and emits `Parameter` unchanged on
//!   `sky://statusbar/<suffix>`.
//! - `MUST` use the canonical `sky://statusbar/` prefix (no hyphen) to match
//!   every other emit site in the statusbar group.
//!
//! ## Limits
//!
//! - Does not validate the method suffix; any suffix after `statusBar.` is
//!   forwarded verbatim and the Sky shim owns unknown suffixes.
//! - Assumes `MethodName` starts with `statusBar.` and is char-boundary safe at
//!   that offset; the slice panics otherwise.

/// Handle `statusBar.update` and `statusBar.dispose`.
///
/// Derives the Sky event name from the wire method suffix and emits on
/// `sky://statusbar/<suffix>`; the canonical prefix is `sky://statusbar/` (no
/// hyphen).
///
/// # Panics
///
/// Panics when `MethodName` is shorter than the `statusBar.` prefix or the
/// prefix boundary is not a UTF-8 character boundary.
pub async fn Fn(Host: &dyn VineHost, MethodName: &str, Parameter: &Value) {
	let EventName =
		format!("sky://statusbar/{}", &MethodName["statusBar.".len()..]);

	dev_log!("grpc", "[StatusBarLifecycle] emit {}", EventName);

	Host.EmitToRenderer(&EventName, Parameter.clone());
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
