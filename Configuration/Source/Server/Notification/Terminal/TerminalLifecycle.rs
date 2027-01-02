//! # Vine::Server::Notification::Actions::Terminal::TerminalLifecycle: `terminal.*` notifications
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>)`: emits `Parameter` unchanged on
//!   `sky://terminal/<suffix>` for every method, then for a `handle` of the
//!   form `"terminal:<id>"` parses `<id>` as `u64` and dispatches
//!   `terminal.sendText` to `Host.SpawnSendTextToTerminal` and
//!   `terminal.dispose` to `Host.SpawnDisposeTerminal`.
//! - Refuses a missing or unparsable handle: skips the PTY call after the
//!   renderer emit (mechanism: `and_then` parse + `match` on `Option`).
//!
//! ## Limits
//!
//! - Does not validate the method suffix or require `MethodName` to start with
//!   `terminal.`; the slice panics if shorter or not on a character boundary.
//! - Only `sendText` and `dispose` reach the host; `show` and `hide` only emit.
//! - Embedders without terminal support see a no-op because the host methods do
//!   nothing.

/// Handle `terminal.sendText`, `terminal.show`, `terminal.hide`, and
/// `terminal.dispose`.
///
/// Relays `sky://terminal/<suffix>` to the renderer so the xterm panel can
/// show, hide, print text, or remove itself, then drives the underlying PTY
/// through `VineHost::SpawnSendTextToTerminal` or
/// `VineHost::SpawnDisposeTerminal` when `handle` carries a `"terminal:<id>"`
/// value.
///
/// # Panics
///
/// Panics when `MethodName` is shorter than the `terminal.` prefix or the
/// prefix boundary is not a UTF-8 character boundary.
pub async fn Fn(Host: &dyn VineHost, MethodName: &str, Parameter: &Value) {
	Host.EmitToRenderer(
		&format!("sky://terminal/{}", &MethodName["terminal.".len()..]),
		Parameter.clone(),
	);

	// Terminal handles from Extension Host may arrive as `"terminal:N"`; strip
	// the prefix to recover the numeric id the provider expects.
	let HandleNumeric = Hosted::JSON::Field::Str::Fn(&Parameter, "handle")
		.and_then(|S| S.trim_start_matches("terminal:").parse::<u64>().ok());

	match HandleNumeric {
		Some(TerminalID) => {
			match MethodName {
				"terminal.sendText" => {
					let Text = V!(Parameter |> Key("text") |> Texted |> Or("") |> Genic);

					dev_log!(
						"grpc",
						"[TerminalLifecycle] sendText id={} len={}",
						TerminalID,
						Text.len()
					);

					Host.SpawnSendTextToTerminal(TerminalID, Text);
				},

				"terminal.dispose" => {
					dev_log!(
						"grpc",
						"[TerminalLifecycle] dispose id={}",
						TerminalID
					);

					Host.SpawnDisposeTerminal(TerminalID);
				},

				_ => {},
			}
		},

		None => {},
	}
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
