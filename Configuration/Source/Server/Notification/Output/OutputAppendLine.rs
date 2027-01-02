//! # Vine::Server::Notification::UI::Output::OutputAppendLine: `output.appendLine`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `channel` and `text`, appends a newline
//!   to `text`, and emits `sky://output/append` with the generated
//!   `OutputAppendDTO` `{ channel, value }`, keeping one append code path in
//!   Sky.
//!
//! ## Limits
//!
//! - Nothing locally: missing `channel` or `text` defaults to empty, and the
//!   newline is appended unconditionally.

/// Handles `output.appendLine` by appending `text` plus a newline to the
/// named channel and emitting on `sky://output/append`.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Channel = V!(Parameter |> Key("channel") |> Texted |> Or(""));

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://output/append",
		json!(OutputAppendDTO {
			channel: Channel.to_string(),
			value: format!("{}\n", Text),
		}),
	);

	dev_log!(
		"grpc",
		"[Output] appendLine channel={} bytes={}",
		Channel,
		Text.len()
	);
}

use serde_json::{Value, json};
use Common::Generated::Contract::CrossLanguage::OutputAppendDTO;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
