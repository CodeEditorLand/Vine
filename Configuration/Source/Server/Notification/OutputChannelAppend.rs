//! Extension Host `outputChannel.append` notification. Twin of `output.append`;
//! see `OutputCreate.rs` for the duplicate-wire rationale.
//!
//! Tries the per-channel coalescer first; falls back to legacy
//! per-append emit when `OutputCoalesce=0` is set or when the payload
//! has no `value` field. Channel-aware dev_log tagging routes Git/SCM
//! to `grpc`, everything else to `output-verbose`.

use serde_json::Value;

use crate::{
	Host::{RendererEmitter, VineHost},
	Server::Notification::OutputChannelCoalesce,
	dev_log,
};

/// Handles : `outputChannel.append` Twin of `output.append`; see
/// `OutputCreate.rs` for the duplicate-wire rationale.  Tries the per-channel
/// coalescer first; falls back to legacy per-append emit when
/// `OutputCoalesce=0` is set or when the payload has no `value` field.
/// Channel-aware dev_log tagging routes Git/SCM to `grpc`, everything else to
/// `output-verbose`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let ChannelName = (Parameter)
		.get("channel")
		.or_else(|| (Parameter).get("name"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("?");

	match (Parameter).get("value").and_then(::serde_json::Value::as_str).map(
		|Text| {
			OutputChannelCoalesce::Fn(
				Host.RendererEmitter(),
				ChannelName.to_string(),
				Text.to_string(),
			)
		},
	) {
		Some(true) => return,

		_ => {},
	}

	Host.EmitToRenderer("sky://output/append", Parameter.clone());

	// Char-aware truncation. Slicing at `&S[..200]` panics when byte
	// 200 lands inside a multi-byte UTF-8 codepoint (vscode.git's
	// progress messages contain `•` which is 3 bytes); walk char
	// boundaries instead.

	match ChannelName.eq_ignore_ascii_case("git")
		|| ChannelName.eq_ignore_ascii_case("source control")
		|| ChannelName.eq_ignore_ascii_case("scm")
	{
		true => {
			dev_log!(
				"grpc",
				"[OutputChannel:{}] {}",
				ChannelName,
				(Parameter)
					.get("value")
					.and_then(::serde_json::Value::as_str)
					.map(|S| {
						match S.len() > 200 {
							true => {
								let CutAt = S
									.char_indices()
									.map(|(Index, _)| Index)
									.take_while(|Index| *Index <= 200)
									.last()
									.unwrap_or(0);
								format!("{}...", &S[..CutAt])
							},
							false => S.to_string(),
						}
					})
					.unwrap_or(String::from("<no-value>"))
					.trim_end_matches('\n')
			);
		},

		false => {
			dev_log!(
				"output-verbose",
				"[OutputChannel] append channel={}",
				ChannelName
			);
		},
	}
}
