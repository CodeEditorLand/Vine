//! # Vine::Server::Notification::SCM::RegisterSCMResourceGroup: `register_scm_resource_group`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `scmHandle` / `scm_handle` (number,
//!   default `0`) and `groupId` / `group_id`; returns without registering when
//!   `groupId` is empty, otherwise awaits `UpdateSourceControlGroup` with an
//!   empty `resourceStates` list and emits `sky://scm/registerGroup`.
//! - `MUST` log and drop an empty `groupId` before any side effect (mechanism:
//!   early return).
//!
//! ## Limits
//!
//! - Does not verify that the provider handle was previously registered; the
//!   embedder decides what an unknown handle means.
//! - The `scmHandle` number is cast to `u32`; out-of-range or negative values
//!   are not refused here.

/// Handles `register_scm_resource_group` by seeding the group with an empty
/// `resourceStates` list and emitting `sky://scm/registerGroup` so the
/// renderer can materialise the group header row.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let SCMHandle =
		V!(Alias_Number(Parameter, "scmHandle", "scm_handle", 0)) as u32;

	let GroupHandleStr =
		V!(Alias_Owned(Parameter, "groupHandle", "group_handle", ""));

	let GroupID = V!(Alias_Owned(Parameter, "groupId", "group_id", ""));

	let Label = V!(Parameter |> Key("label") |> Texted |> Or(GroupID.as_str()) |> Genic);

	if GroupID.is_empty() {
		dev_log!(
			"provider-register",

			"[ProviderRegister] scm-group skip: missing group_id"
		);

		return;
	}

	// Field names match `SourceControlManagement::DTO::GroupUpdate::Struct`'s
	// camelCase wire shape.
	let GroupData = json!({
		"groupId": &GroupID,
		"label": &Label,
		"providerHandle": SCMHandle,
		"resourceStates": [],
	});

	// Side effect 1 - seed group state (upsert on first call).
	Host.UpdateSourceControlGroup(SCMHandle, GroupData).await;

	// Side effect 2 - renderer materialises the group header row.
	Host.EmitToRenderer(
		"sky://scm/registerGroup",

		json!({
			"groupHandle": &GroupHandleStr,
			"groupId": &GroupID,
			"label": &Label,
			"scmHandle": SCMHandle,
		}),
	);

	dev_log!(
		"grpc",

		"[SCM] register group scm_handle={} group_id={} label={}",

		SCMHandle,

		GroupID,

		Label
	);
}

use serde_json::{Value, json};

use crate::{Host::VineHost::Trait as VineHost, dev_log};
