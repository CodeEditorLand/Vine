//! # Vine::Server::Notification::OutputChannelHide: `outputChannel.hide`
//!
//! ## What this is
//!
//! Handles the `outputChannel.hide` notification and forwards to Sky as
//! `sky://output/show { visible: false, channel }` so the workbench panel
//! dismisses the channel through the same handler as `show()`.
//!
//! ## What it refuses
//!
//! - Nothing locally: the channel is read from `channel`/`name`/`handle`,
//!   defaulting to empty.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : `outputChannel.hide` Forwards to Sky as `sky://output/show {
/// visible: false, channel }` so the workbench panel can dismiss the channel
/// via the same handler that processes `show()` calls..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Channel = V!(Alias3_Text(Parameter, "channel", "name", "handle", ""));

	Host.EmitToRenderer(
		"sky://output/show",

		json!({
			"visible": false,
			"channel": Channel,
		}),
	);

	dev_log!("grpc", "[OutputChannel] hide channel={}", Channel);
}
