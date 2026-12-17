//! # Vine::Server::Notification::Support::RelayToSky: emit + dev log
//!
//! ## What this is
//!
//! Collapses the `Host.EmitToRenderer(SkyEvent, Parameter)` + `dev_log!(tag,
//! line)` pair used by pure-relay notification atoms into one call, taking
//! `&dyn VineHost` so handlers stay decoupled from the embedder runtime.
//!
//! ## What it refuses
//!
//! - Nothing locally: an empty `LogLine` skips the log call; the event is
//!   always emitted.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Collapses `EmitToRenderer` + `dev_log` into a single call for pure-relay
/// notification atoms.
///
/// # Parameters
///
/// * `Host` - the embedder host interface.
/// * `SkyEvent` - the `sky://...` renderer event name.
/// * `Parameter` - JSON payload to emit.
/// * `LogTag` - dev-log tag (`"grpc"`, `"output-verbose"`, ...).
/// * `LogLine` - pre-formatted message; skipped when empty.
pub fn Fn(
	Host:&dyn VineHost,

	SkyEvent:&str,

	Parameter:&Value,

	LogTag:&str,

	LogLine:&str,
) {

	Host.EmitToRenderer(SkyEvent, Parameter.clone());

	if !LogLine.is_empty() {
		dev_log!(LogTag, "{}", LogLine);
	}
}
