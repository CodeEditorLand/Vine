//! # Vine::Server::Notification::UI::Output::OutputChannelHide: `outputChannel.hide`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: emits `sky://output/show` with the generated
//!   `OutputShowDTO` `{ channel: <Channel>, visible: false }`, reading
//!   `<Channel>` from `channel`, else `name`, else `handle`, defaulting to
//!   `""`, and logs the channel.
//!
//! ## Limits
//!
//! - Does not check that the channel exists: an absent name becomes `""` and is
//!   still emitted.

/// Handles `outputChannel.hide` by emitting `sky://output/show` with
/// `visible: false` for the channel named by `channel`, `name` or `handle`.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let Channel = V!(Alias3_Text(Parameter, "channel", "name", "handle", ""));

	Host.EmitToRenderer(
		"sky://output/show",
		json!(OutputShowDTO {
			channel: Channel.to_string(),
			preserve_focus: None,
			visible: Some(false),
		}),
	);

	dev_log!("grpc", "[OutputChannel] hide channel={}", Channel);
}

use serde_json::{Value, json};
use Common::Generated::Contract::CrossLanguage::OutputShowDTO;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
