//! # Vine::Server::Notification::OutputChannelReplace: `outputChannel.replace`
//!
//! ## What this is
//!
//! Handles the extension host `outputChannel.replace` notification (atomic
//! buffer replacement equivalent to clear + append, rendered as one workbench
//! frame) and relays it to `sky://output/replace`.
//!
//! ## What it refuses
//!
//! - Nothing locally: the payload is relayed as-is through `RelayToSky`.

use serde_json::Value;

use crate::{Host::VineHost, Server::Notification::Support::RelayToSky};

/// Handles : `outputChannel.replace` Atomic buffer replacement: equivalent to
/// `clear` + `append`, but rendered as a single workbench frame so the user
/// does not see an empty flash..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	RelayToSky::Fn(
		Host,

		"sky://output/replace",

		Parameter,

		"grpc",

		"[OutputChannel] replace",
	);
}
