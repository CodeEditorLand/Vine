//! # Vine::Server::Notification::Actions::Support::RelayToSky: emit to the renderer and dev log
//!
//! ## Contract
//!
//! - `Fn(<Host>, <SkyEvent>, <Parameter>, <LogTag>, <LogLine>)`: emits
//!   `Parameter` unchanged on `SkyEvent`, then logs `LogLine` under `LogTag`
//!   only when `LogLine` is non-empty.
//! - `MUST` emit the event even when `LogLine` is empty; only the log call is
//!   conditional (mechanism: `if !LogLine.is_empty()`).
//!
//! ## Limits
//!
//! - Does not wait for or confirm renderer handling; `EmitToRenderer` is
//!   fire-and-forget.
//! - Does not format the log line; the caller passes a preformatted string.

/// Emit `Parameter` on `SkyEvent` and log `LogLine` under `LogTag` when it is
/// non-empty.
///
/// Collapses the `EmitToRenderer` + `dev_log` pair used by pure-relay
/// notification atoms into one call; takes `&dyn VineHost` so handlers stay
/// decoupled from the embedder runtime.
pub fn Fn(
	Host: &dyn VineHost,

	SkyEvent: &str,

	Parameter: &Value,

	LogTag: &str,

	LogLine: &str,
) {
	Host.EmitToRenderer(SkyEvent, Parameter.clone());

	if !LogLine.is_empty() {
		dev_log!(LogTag, "{}", LogLine);
	}
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
