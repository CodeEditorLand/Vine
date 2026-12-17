//! # Vine::Server::Notification::UnregisterSCMProvider: `unregister_scm_provider`
//!
//! ## What this is
//!
//! Handles `unregister_scm_provider` from `createSourceControl(...).dispose()`:
//! uses the explicit `handle` when sent, otherwise recomputes the DJB-31 hash
//! of `scmId` that `RegisterSCMProvider` used, then unregisters and emits
//! `sky://scm/unregister`.
//!
//! ## What it refuses
//!
//! - Neither handle nor `scmId`: logs a skip and returns without unregistering.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `unregister_scm_provider` Emitted when
/// `vscode.scm.createSourceControl(...).dispose()` fires. Resolves the provider
/// handle: uses the explicit `handle` field when sends it, otherwise recomputes
/// the DJB-31 hash of `scmID` that `RegisterSCMProvider` used when it
/// originally registered the provider (necessary because Cocoon's dispose path
/// only carries the string id)..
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
