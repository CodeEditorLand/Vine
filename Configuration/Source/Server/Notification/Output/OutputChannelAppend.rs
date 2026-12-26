//! # Vine::Server::Notification::Output::OutputChannelAppend: `outputChannel.append`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads the channel name (`channel`, else `name`,
//!   else `?`) and the `value`; tries the per-channel coalescer
//!   (`OutputChannelCoalesce::Fn`) first and returns when it enqueued the text.
//! - `MUST` fall back to an inline per-append emit on `sky://output/append`
//!   when the coalescer is disabled (`OutputCoalesce=0`), its bounded queue is
//!   full, the flusher is closed, or the payload has no `value` field.
//! - `MUST` tag the dev log by channel: the git family (`git`, `source
//!   control`, `scm`) logs at `grpc` with the value truncated at a char
//!   boundary past 200 chars; everything else logs at `output-verbose`.
//!
//! ## Limits
//!
//! - Does not truncate the value it forwards: the coalescer and the renderer
//!   emit see the full text; the 200-char truncation applies to the git-family
//!   dev-log line only.

/// Handle `outputChannel.append`, the twin of `output.append`.
///
/// Tries the per-channel coalescer first; falls back to an inline per-append
/// emit on `sky://output/append` when the coalescer is disabled
/// (`OutputCoalesce=0`), its bounded queue is full, the flusher is closed, or
/// the payload has no `value` field. Channel-aware dev-log tagging routes the
/// git family to `grpc`, everything else to `output-verbose`.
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

use serde_json::Value;

use crate::{
	Host::{
		RendererEmitter::Trait as RendererEmitter,
		VineHost::Trait as VineHost,
	},
	Server::Notification::Output::OutputChannelCoalesce,
	dev_log,
};
