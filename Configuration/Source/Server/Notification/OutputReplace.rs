//! # Vine::Server::Notification::OutputReplace: `output.replace`
//!
//! ## What this is
//!
//! Handles the `output.replace` notification (swap the channel's contents),
//! mapped to `sky://output/clear` followed by `sky://output/append` since Sky
//! has no dedicated replace listener.
//!
//! ## What it refuses
//!
//! - Nothing locally: missing channel/text default to empty.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : `output.replace` notification: swap the channel's entire contents.
/// Mapped to `clear` + `append` since Sky has no dedicated
/// `sky://output/replace` listener yet..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Channel = V!(Parameter |> Key("channel") |> Texted |> Or(""));

	let Text = V!(Parameter |> Key("text") |> Texted |> Or(""));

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
