//! Extension Host → `unregister_scm_provider` notification.
//! Emitted when `vscode.scm.createSourceControl(...).dispose()` fires.
//! Resolves the provider handle: uses the explicit `handle` field when
//! Extension Host sends it, otherwise recomputes the DJB-31 hash of `scmID`
//! that `RegisterSCMProvider` used when it originally registered the provider
//! (necessary because Cocoon's dispose path only carries the string id).

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, Template::V, dev_log};

/// Handles : → `unregister_scm_provider` Emitted when
/// `vscode.scm.createSourceControl(...).dispose()` fires. Resolves the provider
/// handle: uses the explicit `handle` field when sends it, otherwise recomputes
/// the DJB-31 hash of `scmID` that `RegisterSCMProvider` used when it
/// originally registered the provider (necessary because Cocoon's dispose path
/// only carries the string id)..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let SCMID = V!(Alias_Owned(Parameter, "scmId", "scm_id", ""));

	let DirectHandle =
		T!(Parameter |> Key("handle") |> Numbered).map(|H| H as u32);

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
