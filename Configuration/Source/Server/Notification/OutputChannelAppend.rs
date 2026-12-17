//! # Vine::Server::Notification::OutputChannelAppend: `outputChannel.append`
//!
//! ## What this is
//!
//! Twin of `output.append`: tries the per-channel coalescer first and falls
//! back to a legacy per-append emit when `OutputCoalesce=0` or the payload has
//! no `value`; channel-aware dev-log tagging routes Git/SCM to `grpc`.
//!
//! ## What it refuses
//!
//! - Nothing locally: a payload without `value` falls back to the legacy emit
//!   path.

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

	let ChannelName = V!(Alias_Text(Parameter, "channel", "name", "?"));

	match V!(
		Parameter
			|> Key("value")
			|> Texted
			|> Map(|Text| {
				OutputChannelCoalesce::Fn(
					Host.RendererEmitter(),

					ChannelName.to_string(),

					Text.to_string(),
				)
			})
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

				V!(
					Parameter
						|> Key("value")
						|> Texted
						|> Map(|S| match S.len() > 200 {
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
						})
						|> Or(String::from("<no-value>"))
				)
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
