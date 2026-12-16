//! Extension Host → `register_scm_resource_group` notification.
//!
//! Pairs with `RegisterSCMProvider`. An SCM provider creates one or more
//! resource groups (Git's "Changes", "Staged Changes", "Merge Changes").
//! Two side effects:
//! 1. `VineHost::UpdateSourceControlGroup` seeds the group with an empty
//!    `resourceStates` list so subsequent `update_scm_group` calls find it.
//! 2. `sky://scm/registerGroup` renderer event materialises the group header
//!    row in the SCM viewlet.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `register_scm_resource_group`  Pairs with `RegisterSCMProvider`.
/// An SCM provider creates one or more resource groups (Git's "Changes",
/// "Staged Changes", "Merge Changes"). Two side effects: 1.
/// `VineHost::UpdateSourceControlGroup` seeds the group with an empty
/// `resourceStates` list so subsequent `update_scm_group` calls find it. 2.
/// `sky://scm/registerGroup` renderer event materialises the group header row
/// in the SCM viewlet..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let SCMHandle = (Parameter)
		.get("scmHandle")
		.or_else(|| (Parameter).get("scm_handle"))
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(0) as u32;

	let GroupHandleStr = (Parameter)
		.get("groupHandle")
		.or_else(|| (Parameter).get("group_handle"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let GroupID = (Parameter)
		.get("groupId")
		.or_else(|| (Parameter).get("group_id"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let Label = (Parameter)
		.get("label")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or(GroupID.as_str())
		.to_string();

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
