//! # Vine::Server::Notification::Output::OutputChannelReplace: `outputChannel.replace`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: relays `<Parameter>` unchanged to
//!   `sky://output/replace` through `RelayToSky`, logging under `grpc` with the
//!   line `[OutputChannel] replace`.
//!
//! ## Limits
//!
//! - Does not inspect or validate the payload; whatever arrives is relayed.

/// Handles `outputChannel.replace` by relaying the payload unchanged to
/// `sky://output/replace`.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	RelayToSky::Fn(
		Host,

		"sky://output/replace",

		Parameter,

		"grpc",

		"[OutputChannel] replace",
	);
}

use serde_json::Value;

use crate::{
	Host::VineHost::Trait as VineHost,
	Server::Notification::Support::RelayToSky,
};
