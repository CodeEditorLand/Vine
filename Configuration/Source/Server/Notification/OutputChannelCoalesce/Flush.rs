//! # OutputChannelCoalesce::Flush: one coalesced emit
//!
//! ## What this is
//!
//! Emits one `sky://output/append` carrying the accumulated text for a channel,
//! and logs the size - at `grpc` level for the git family, `output-verbose`
//! otherwise.
//!
//! ## What it refuses
//!
//! - A silent flush: every flush logs its channel, byte count and line count.

use std::sync::Arc;

use serde_json::json;

use crate::{Host::RendererEmitter, dev_log};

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
