//! # Vine::Server::Notification::UpdateSCMGroup: `update_scm_group`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: resolves `scmHandle`/`scm_handle` or the
//!   `<scm_handle>/<group_id>` prefix of `groupHandle`/`group_handle`, and
//!   `groupId` from that suffix or legacy `groupId`/`group_id`; persists the
//!   snapshot via `Host.UpdateSCMGroupMarkers` when a handle is known, emits
//!   `sky://scm/updateGroup` with `{ groupHandle, groupId, providerId,
//!   resourceStates, scmHandle }`, and logs.
//! - Refuses a missing `scmHandle` and empty `providerId`: logs a skip and
//!   returns before persisting or emitting (mechanism: `if
//!   ResolvedSCMHandle.is_none() && LegacyProviderID.is_empty()`).
//! - Refuses an empty resolved `group_id`: logs a skip and returns before
//!   persisting or emitting (mechanism: `if ResolvedGroupID.is_empty()`).
//!
//! ## Limits
//!
//! - Does not persist when only legacy `provider_id` is present and no numeric
//!   `scmHandle` resolves; the renderer event is still emitted.
//! - Does not validate `resourceStates`; a missing value defaults to an empty
//!   JSON array.
//! - A `groupHandle` without `/` yields no handle or group id from the split,
//!   so `groupId` falls back to legacy `group_id` or is refused.
//! - Does not report a non-numeric handle prefix as an error; parsing yields
//!   `None`.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handle `update_scm_group`, a fire-and-forget resource-state update for an
/// SCM group.
///
/// Persists the snapshot through `VineHost::UpdateSCMGroupMarkers` so the
/// boot-time replay (`sky:replay-events`) can re-emit it for late subscribers,
/// and emits `sky://scm/updateGroup` so the SCM viewlet updates without a
/// request/response round trip.
///
/// `group_handle` is `"<scm_handle>/<group_id>"`; the code splits on `/` to
/// expose a flat `groupId` and probes legacy `provider_id`/`group_id` flat keys
/// as fallback.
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
			"groupHandle": &GroupHandle,
			"groupId": &ResolvedGroupID,
			"providerId": &LegacyProviderID,
			"resourceStates": ResourceStates,
			"scmHandle": ResolvedSCMHandle,
		}),
	);

	dev_log!(
		"grpc",
		"[SCMGroup] scm_handle={:?} group={} resources={}",
		ResolvedSCMHandle,
		ResolvedGroupID,
		V!(ResourceStates.as_array() |> Map(Vec::len) |> Or(0))
	);
}
