//! # Vine::Server::Notification::OutputAppendLine: `output.appendLine`
//!
//! ## What this is
//!
//! Handles `output.appendLine` by appending `text` plus a newline to the named
//! channel on `sky://output/append`, keeping one append code path in Sky.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing channel/text default to empty.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles `output.appendLine` by appending `text` plus a newline to the
/// named channel and emitting on `sky://output/append`.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Channel = V!(Parameter |> Key("channel") |> Texted |> Or(""));

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

	Host.EmitToRenderer(
		"sky://output/append",

		json!({
			"channel": Channel,
			"text": format!("{}\n", Text),
		}),
	);

	dev_log!(
		"grpc",

		"[Output] appendLine channel={} bytes={}",

		Channel,

		Text.len()
	);
}
