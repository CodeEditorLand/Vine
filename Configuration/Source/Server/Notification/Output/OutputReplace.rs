//! # Vine::Server::Notification::Output::OutputReplace: `output.replace`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `sky://output/clear` with the channel,
//!   then `sky://output/append` with `{ "channel": <Channel>, "text": <Text>
//!   }`, where both fields default to `""`; logs the channel and byte count.
//!
//! ## Limits
//!
//! - Emits two renderer events, not one: Sky has no dedicated
//!   `sky://output/replace` listener, so a listener can observe the clear
//!   before the append.

/// Handles `output.replace` by emitting `sky://output/clear` followed by
/// `sky://output/append` for the channel named by `channel`.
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

use serde_json::{Value, json};

use crate::{Host::VineHost::Trait as VineHost, dev_log};
