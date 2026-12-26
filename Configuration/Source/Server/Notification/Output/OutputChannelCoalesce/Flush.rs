//! # Vine::Server::Notification::Output::OutputChannelCoalesce::Flush: one coalesced emit
//!
//! ## Contract
//!
//! - `Fn(<Emitter>, <Channel>, <Payload>)`: emits one `sky://output/append`
//!   with `{ "channel": <Channel>, "value": <Payload> }` and logs the channel,
//!   byte count and newline count.
//! - `MUST` log at `grpc` for the git family (`git`, `source control`, `scm`,
//!   ASCII-case-insensitive) and at `output-verbose` otherwise.
//!
//! ## Limits
//!
//! - The logged line count is `Payload.matches('\n').count()` (newlines, not
//!   lines; a trailing partial line is not counted).

/// Emits one coalesced `sky://output/append` and logs its size.
pub(crate) fn Fn(
	Emitter:&Arc<dyn RendererEmitter>,

	Channel:&str,

	Payload:&str,
) {

	Emitter.Emit(
		"sky://output/append",

		json!({
			"channel": Channel,
			"value": Payload,
		}),
	);

	let IsGitFamily = Channel.eq_ignore_ascii_case("git")

		|| Channel.eq_ignore_ascii_case("source control")

		|| Channel.eq_ignore_ascii_case("scm");

	let LineCount = Payload.matches('\n').count();

	if IsGitFamily {
		dev_log!(
			"grpc",

			"[OutputChannel:{}] flush bytes={} lines~{}",

			Channel,

			Payload.len(),

			LineCount
		);
	} else {
		dev_log!(
			"output-verbose",

			"[OutputChannel] flush channel={} bytes={} lines~{}",

			Channel,

			Payload.len(),

			LineCount
		);
	}
}

use std::sync::Arc;

use serde_json::json;

use crate::{Host::RendererEmitter::Trait as RendererEmitter, dev_log};
