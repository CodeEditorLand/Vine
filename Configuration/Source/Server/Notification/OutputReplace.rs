//! Extension Host `output.replace` notification - swap the channel's entire
//! contents. Mapped to `clear` + `append` since Sky has no dedicated
//! `sky://output/replace` listener yet.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : `output.replace` notification: swap the channel's entire contents.
/// Mapped to `clear` + `append` since Sky has no dedicated
/// `sky://output/replace` listener yet..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Channel = T!(Texted(Parameter, "channel", ""));

	let Text = T!(Texted(Parameter, "text", ""));

	Host.EmitToRenderer("sky://output/clear", json!({ "channel": Channel }));

	Host.EmitToRenderer(
		"sky://output/append",
		json!({
			"channel": Channel,
			"text": Text,
		}),
	);

	dev_log!(
		"grpc",
		"[Output] replace channel={} bytes={}",
		Channel,
		Text.len()
	);
}
