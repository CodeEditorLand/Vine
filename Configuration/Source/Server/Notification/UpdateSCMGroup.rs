//! Extension Host → `update_scm_group` notification.
//! Fire-and-forget resource-state update for an SCM group. Two side effects:
//! 1. Persist the snapshot via `VineHost::UpdateSCMGroupMarkers` so the
//!    boot-time replay (`sky:replay-events`) can re-emit it for late
//!    subscribers (without this, only live arrivals are visible).
//! 2. `sky://scm/updateGroup` renderer event so the SCM viewlet updates without
//!    waiting for a request/response round-trip.
//!
//! `group_handle` is `"<scm_handle>/<group_id>"` per `SCMNamespace.ts:77`.
//! Splits on `/` to expose a flat `groupID` for the renderer payload;
//! legacy `provider_id`/`group_id` flat keys are probed as fallback.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `update_scm_group` Fire-and-forget resource-state update for an
/// SCM group. Two side effects: 1. Persist the snapshot via
/// `VineHost::UpdateSCMGroupMarkers` so the boot-time replay
/// (`sky:replay-events`) can re-emit it for late subscribers (without this,
/// only live arrivals are visible). 2. `sky://scm/updateGroup` renderer event
/// so the SCM viewlet updates without waiting for a request/response
/// round-trip.  `group_handle` is `"<scm_handle>/<group_id>"` per
/// `SCMNamespace.ts:77`. Splits on `/` to expose a flat `groupID` for the
/// renderer payload; legacy `provider_id`/`group_id` flat keys are probed as
/// fallback..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let SCMHandle = (Parameter)
		.get("scmHandle")
		.or_else(|| (Parameter).get("scm_handle"))
		.and_then(::serde_json::Value::as_u64)
		.map(|Each| Each as u32);

	let GroupHandle = (Parameter)
		.get("groupHandle")
		.or_else(|| (Parameter).get("group_handle"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let LegacyProviderID = (Parameter)
		.get("providerId")
		.or_else(|| (Parameter).get("provider_id"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let LegacyGroupID = (Parameter)
		.get("groupId")
		.or_else(|| (Parameter).get("group_id"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let ResourceStates = (Parameter)
		.get("resourceStates")
		.or_else(|| (Parameter).get("resource_states"))
		.cloned()
		.unwrap_or_else(|| ::serde_json::Value::Array(::std::vec::Vec::new()));

	// Split `"<scm_handle>/<group_id>"` into its components.
	let (HandleFromString, GroupIDFromHandle) =
		match GroupHandle.split_once('/') {
			Some((H, G)) => (H.parse::<u32>().ok(), G.to_string()),

			None => (None, String::new()),
		};

	let ResolvedSCMHandle = SCMHandle.or(HandleFromString);

	let ResolvedGroupID = if !GroupIDFromHandle.is_empty() {
		GroupIDFromHandle
	} else if !LegacyGroupID.is_empty() {
		LegacyGroupID
	} else {
		String::new()
	};

	if ResolvedSCMHandle.is_none() && LegacyProviderID.is_empty() {
		dev_log!(
			"grpc",
			"[SCMGroup] skip: missing scm_handle / provider_id \
			 (group_handle={:?} group={:?})",
			GroupHandle,
			ResolvedGroupID
		);

		return;
	}

	if ResolvedGroupID.is_empty() {
		dev_log!(
			"grpc",
			"[SCMGroup] skip: missing group_id (scm_handle={:?} \
			 group_handle={:?})",
			ResolvedSCMHandle,
			GroupHandle
		);

		return;
	}

	// Persist snapshot for boot-time replay.
	match ResolvedSCMHandle {
		Some(Handle) => {
			Host.UpdateSCMGroupMarkers(
				Handle,
				&ResolvedGroupID,
				&ResourceStates,
			);
		},

		None => {},
	}

	Host.EmitToRenderer(
		"sky://scm/updateGroup",
		json!({
			"scmHandle": ResolvedSCMHandle,
			"providerId": &LegacyProviderID,
			"groupHandle": &GroupHandle,
			"groupId": &ResolvedGroupID,
			"resourceStates": ResourceStates,
		}),
	);

	dev_log!(
		"grpc",
		"[SCMGroup] scm_handle={:?} group={} resources={}",
		ResolvedSCMHandle,
		ResolvedGroupID,
		ResourceStates.as_array().map(Vec::len).unwrap_or(0)
	);
}
