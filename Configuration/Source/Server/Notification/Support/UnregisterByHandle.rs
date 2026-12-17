//! # Vine::Server::Notification::Support::UnregisterByHandle: provider unregister
//!
//! ## What this is
//!
//! Shared helper for every `unregister_*_provider` atom: reads the `handle`
//! u32 from the parameter, calls `VineHost::UnregisterProvider` and emits a
//! tagged dev-log line with the provider kind label.
//!
//! ## What it refuses
//!
//! - A zero or missing handle: logs a skip and returns without unregistering.

use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Centralised provider-unregistration handler shared by all
/// `unregister_*_provider` atoms.
///
/// Reads the `handle` field from `Parameter`, calls
/// `Host.UnregisterProvider`, and logs the event.
///
/// # Parameters
///
/// * `Host` - the embedder host interface.
/// * `Parameter` - JSON payload containing a `handle` field.
/// * `TypeName` - provider kind label used in log output (e.g. `"task"`).
///
/// # Behaviour
///
/// When `handle` is zero or missing, the call is silently skipped with a
/// dev-log warning. Otherwise `Host.UnregisterProvider` is invoked with
/// the parsed handle.
pub fn Fn(Host:&dyn VineHost, Parameter:&Value, TypeName:&str) {

	let Handle = V!(Parameter |> Key("handle") |> Numbered |> Or(0)) as u32;

	if Handle == 0 {
		dev_log!(
			"provider-register",

			"[ProviderUnregister] {} skip: missing handle",

			TypeName
		);

		return;
	}

	Host.UnregisterProvider(Handle);

	dev_log!(
		"provider-register",

		"[ProviderUnregister] {} handle={}",

		TypeName,

		Handle
	);
}
