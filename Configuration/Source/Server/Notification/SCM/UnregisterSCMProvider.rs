//! # Vine::Server::Notification::SCM::UnregisterSCMProvider: `unregister_scm_provider`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: resolves the provider handle from the explicit
//!   `handle` when present, otherwise recomputes the DJB-31 hash of
//!   `scmId`/`scm_id`; calls `Host.UnregisterProvider`, emits
//!   `sky://scm/unregister` with `{ scmId }`, and logs.
//! - Refuses a missing handle and an empty `scmId`: logs a skip and returns
//!   without unregistering or emitting (mechanism: `if SCMID.is_empty() &&
//!   DirectHandle.is_none()`).
//!
//! ## Limits
//!
//! - Does not verify that the handle names an SCM provider; an explicit handle
//!   is accepted even when `scmId` is empty, and the event carries an empty
//!   `scmId`.
//! - The DJB-31 fold uses `u32` wrapping arithmetic; it does not detect hash
//!   collisions.
//! - Does not reject handles above `u32::MAX`; the `as u32` cast truncates.

/// Handle `unregister_scm_provider`, emitted when
/// `vscode.scm.createSourceControl(...).dispose()` fires.
///
/// Uses the explicit `handle` when sent; otherwise recomputes the DJB-31 hash
/// of `scmId` that `RegisterSCMProvider` used when it registered the provider.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let SCMID = V!(Alias_Owned(Parameter, "scmId", "scm_id", ""));

	let DirectHandle =
		V!(Parameter |> Key("handle") |> Numbered).map(|H| H as u32);

	if SCMID.is_empty() && DirectHandle.is_none() {
		dev_log!(
			"provider-register",

			"[ProviderUnregister] scm skip: missing handle / scmId"
		);

		return;
	}

	let Handle = DirectHandle.unwrap_or_else(|| {
		SCMID
			.as_bytes()
			.iter()
			.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32))
	});

	Host.UnregisterProvider(Handle);

	Host.EmitToRenderer("sky://scm/unregister", json!({ "scmId": SCMID }));

	dev_log!(
		"provider-register",

		"[ProviderUnregister] scm scm_id={} handle={}",

		SCMID,

		Handle
	);
}

use serde_json::{Value, json};

use crate::{Host::VineHost::Trait as VineHost, dev_log};
