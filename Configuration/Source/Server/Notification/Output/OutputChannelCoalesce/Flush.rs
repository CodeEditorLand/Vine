//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Flush: one coalesced emit
//!
//! ## Contract
//!
//! - `Fn(<Emitter>, <Channel>, <Payload>)`: emits one `sky://output/append`
//!   with the generated `OutputAppendDTO` `{ channel: <Channel>, value:
//!   <Payload> }` and logs the channel, byte count and newline count.
//! - `MUST` log at `grpc` for the git family (`git`, `source control`, `scm`,
//!   ASCII-case-insensitive) and at `output-verbose` otherwise.
//!
//! ## Limits
//!
//! - The logged line count is `Payload.matches('\n').count()` (newlines, not
//!   lines; a trailing partial line is not counted).

/// Emits one coalesced `sky://output/append` and logs its size.
pub(crate) fn Fn(
	Emitter: &Arc<dyn RendererEmitter>,

	Channel: &str,

	Payload: &str,
) {
	Emitter.Emit(
		"sky://output/append",
		json!(OutputAppendDTO {
			channel: Channel.to_string(),
			value: Payload.to_string(),
		}),
	);

	let IsGitFamily =
		crate::Server::Notification::UI::Output::OutputChannelFamily::Fn(Channel);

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
use Common::Generated::Contract::CrossLanguage::OutputAppendDTO;

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	dev_log,
};
