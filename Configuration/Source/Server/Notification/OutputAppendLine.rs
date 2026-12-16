//! Extension Host `output.appendLine` notification. Appends `text` to the
//! named output channel; we suffix the newline here so the downstream
//! `sky://output/append` listener stays a single append code path (no
//! dedicated `appendLine` listener in Sky).

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles `output.appendLine` by appending `text` plus a newline to the
/// named channel and emitting on `sky://output/append`.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Channel = (Parameter)
		.get("channel")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

	let Text = (Parameter)
		.get("text")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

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
