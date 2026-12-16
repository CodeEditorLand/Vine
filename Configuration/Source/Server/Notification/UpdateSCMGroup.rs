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

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{Host::VineHost, Template::V, dev_log};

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
	let SCMHandle = V!(Alias_Handle(Parameter, "scmHandle", "scm_handle"));

	let GroupHandle =
		V!(Alias_Owned(Parameter, "groupHandle", "group_handle", ""));

	let LegacyProviderID =
		V!(Alias_Owned(Parameter, "providerId", "provider_id", ""));

	let LegacyGroupID = V!(Alias_Owned(Parameter, "groupId", "group_id", ""));

	let ResourceStates =
		V!(Alias_Value(Parameter, "resourceStates", "resource_states"));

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
		T!(ResourceStates.as_array() |> Map(Vec::len) |> Or(0))
	);
}
