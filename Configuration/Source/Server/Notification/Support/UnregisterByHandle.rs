//! # Vine::Server::Notification::Actions::Support::UnregisterByHandle: provider unregister
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>, <TypeName>)`: reads `handle` as `u32` (default
//!   `0`); when non-zero calls `Host.UnregisterProvider(Handle)` and logs the
//!   unregistration with `TypeName`, otherwise logs a skip and returns.
//! - Refuses a zero or missing handle: logs `[ProviderUnregister] <TypeName>
//!   skip: missing handle` and skips `UnregisterProvider` (mechanism: `if
//!   Handle == 0` guard).
//!
//! ## Limits
//!
//! - Does not verify that the handle names a provider of `TypeName`, or that a
//!   provider exists.
//! - Does not reject handles above `u32::MAX`; the `as u32` cast truncates.
//! - Does not surface a host unregister result; `UnregisterProvider` returns
//!   `()`.

/// Unregister a provider by its numeric `handle` and log the event with
/// `TypeName`.
///
/// Reads `handle` from `Parameter`; a zero or missing handle logs a skip and
/// returns without calling `Host.UnregisterProvider`.
pub fn Fn(Host: &dyn VineHost, Parameter: &Value, TypeName: &str) {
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

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
