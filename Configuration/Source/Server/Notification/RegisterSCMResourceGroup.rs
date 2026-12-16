//! Extension Host → `register_scm_resource_group` notification.
//!
//! Pairs with `RegisterSCMProvider`. An SCM provider creates one or more
//! resource groups (Git's "Changes", "Staged Changes", "Merge Changes").
//! Two side effects:
//! 1. `VineHost::UpdateSourceControlGroup` seeds the group with an empty
//!    `resourceStates` list so subsequent `update_scm_group` calls find it.
//! 2. `sky://scm/registerGroup` renderer event materialises the group header
//!    row in the SCM viewlet.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, Template::V, dev_log};

/// Handles : → `register_scm_resource_group`  Pairs with `RegisterSCMProvider`.
/// An SCM provider creates one or more resource groups (Git's "Changes",
/// "Staged Changes", "Merge Changes"). Two side effects: 1.
/// `VineHost::UpdateSourceControlGroup` seeds the group with an empty
/// `resourceStates` list so subsequent `update_scm_group` calls find it. 2.
/// `sky://scm/registerGroup` renderer event materialises the group header row
/// in the SCM viewlet..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let SCMHandle =
		V!(Alias_Number(Parameter, "scmHandle", "scm_handle", 0)) as u32;

	let GroupHandleStr =
		V!(Alias_Owned(Parameter, "groupHandle", "group_handle", ""));

	let GroupID = V!(Alias_Owned(Parameter, "groupId", "group_id", ""));

	let Label = T!(Owned(Parameter, "label", GroupID.as_str()));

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
		"providerHandle": SCMHandle,
		"groupId": &GroupID,
		"label": &Label,
		"resourceStates": [],
	});

	// Side effect 1 - seed group state (upsert on first call).
	Host.UpdateSourceControlGroup(SCMHandle, GroupData).await;

	// Side effect 2 - renderer materialises the group header row.
	Host.EmitToRenderer(
		"sky://scm/registerGroup",
		json!({
			"scmHandle": SCMHandle,
			"groupHandle": &GroupHandleStr,
			"groupId": &GroupID,
			"label": &Label,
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
