//! # Vine::Server::Notification::UI::Output::OutputChannelReplace: `outputChannel.replace`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads the channel (`channel`, else `name`, else
//!   `handle`) and text (`value`, else `text`), emits `sky://output/replace`
//!   with the generated `OutputReplaceDTO` `{ channel, value }`, and logs under
//!   `grpc` with the line `[OutputChannel] replace`.
//!
//! ## Limits
//!
//! - Missing channel or text defaults to `""`; the event still fires.

/// Handles `outputChannel.replace` by emitting the generated
/// `OutputReplaceDTO` on `sky://output/replace`.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Channel = V!(Alias3_Text(Parameter, "channel", "name", "handle", ""));

	let Text = V!(Parameter |> Key("value") |> Texted |> Or(""));

	let Text = match Text.is_empty() {
		true => V!(Parameter |> Key("text") |> Texted |> Or("")),

		false => Text,
	};

	Host.EmitToRenderer(
		"sky://output/replace",
		json!(OutputReplaceDTO {
			channel: Channel.to_string(),
			value: Text.to_string(),
		}),
	);

	dev_log!(
		"grpc",
		"[OutputChannel] replace channel={} bytes={}",
		Channel,
		Text.len()
	);
}

use serde_json::{Value, json};
use Common::Generated::Contract::CrossLanguage::OutputReplaceDTO;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
