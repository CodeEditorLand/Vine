//! # Vine::Server::Notification::UpdateSCMGroup: `update_scm_group`
//!
//! ## Contract
//!
//! - `Resolve(<Parameter>) -> Resolved`: resolves `scmHandle`/`scm_handle` or
//!   the `<scm_handle>/<group_id>` prefix of `groupHandle`/`group_handle`, and
//!   `groupId` from that suffix or the flat `groupId`/`group_id` wire-compat
//!   fallback; also carries `providerId`/`provider_id`, `resourceStates`/
//!   `resource_states` and the raw `groupHandle` for the event.
//! - `Resolved::Refusal() -> Option<&'static str>`: `Missing_Handle` when no
//!   numeric `scmHandle` resolves and `providerId` is empty, `Missing_Group`
//!   when the resolved group id is empty.
//! - `Fn(<Host>, <Parameter>)`: logs a skip and returns on either refusal;
//!   otherwise persists the snapshot via `Host.UpdateSCMGroupMarkers` when a
//!   handle is known and emits `sky://scm/updateGroup` with `{ groupHandle,
//!   groupId, providerId, resourceStates, scmHandle }`, then logs.
//!
//! ## Limits
//!
//! - Does not persist when only `providerId` is present and no numeric
//!   `scmHandle` resolves; the renderer event is still emitted.
//! - Does not validate `resourceStates`; a missing value defaults to an empty
//!   JSON array.
//! - A `groupHandle` without `/` yields no handle or group id from the split,
//!   so `groupId` falls back to the flat `group_id` or is refused.
//! - Does not report a non-numeric handle prefix as an error; parsing yields
//!   `None`.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// The resolved `update_scm_group` fields, independent of the host.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {

	/// Numeric SCM handle from `scmHandle` or the `groupHandle` prefix.
	pub SCMHandle:Option<u32>,

	/// Raw `groupHandle` forwarded on the renderer event.
	pub GroupHandle:String,

	/// `providerId` (or its snake_case wire spelling).
	pub ProviderID:String,

	/// Resolved group id: `groupHandle` suffix, else the flat `groupId`.
	pub GroupID:String,

	/// Resource states, defaulting to an empty array.
	pub ResourceStates:Value,
}

impl Resolved {

	/// The refusal reason, or `None` when the payload is actionable.
	pub fn Refusal(&self) -> Option<&'static str> {
		if self.SCMHandle.is_none() && self.ProviderID.is_empty() {
			return Some("Missing_Handle");
		}

		if self.GroupID.is_empty() {
			return Some("Missing_Group");
		}

		None
	}
}

/// Resolves the `update_scm_group` payload without touching the host.
pub fn Resolve(Parameter:&Value) -> Resolved {

	let SCMHandle = V!(Alias_Handle(Parameter, "scmHandle", "scm_handle"));

	let GroupHandle =
		V!(Alias_Owned(Parameter, "groupHandle", "group_handle", ""));

	let ProviderID =
		V!(Alias_Owned(Parameter, "providerId", "provider_id", ""));

	let FlatGroupID = V!(Alias_Owned(Parameter, "groupId", "group_id", ""));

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
	} else {
		FlatGroupID
	};

	Resolved {
		SCMHandle:ResolvedSCMHandle,

		GroupHandle,

		ProviderID,

		GroupID:ResolvedGroupID,

		ResourceStates,
	}
}

/// Handle `update_scm_group`, a fire-and-forget resource-state update for an
/// SCM group.
///
/// Persists the snapshot through `VineHost::UpdateSCMGroupMarkers` so the
/// boot-time replay (`sky:replay-events`) can re-emit it for late subscribers,
/// and emits `sky://scm/updateGroup` so the SCM viewlet updates without a
/// request/response round trip.
///
/// `groupHandle` is `"<scm_handle>/<group_id>"`; the code splits on `/` to
/// expose a flat `groupId` and accepts the snake_case wire spellings
/// (`scm_handle`, `group_handle`, `provider_id`, `group_id`, `resource_states`)
/// as fallbacks.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let Fields = Resolve(Parameter);

	if let Some(Reason) = Fields.Refusal() {
		dev_log!(
			"grpc",

			"[SCMGroup] skip: {} (scm_handle={:?} group_handle={:?} group={:?})",

			Reason,

			Fields.SCMHandle,

			Fields.GroupHandle,

			Fields.GroupID
		);

		return;
	}

	// Persist snapshot for boot-time replay.
	match Fields.SCMHandle {
		Some(Handle) => {
			Host.UpdateSCMGroupMarkers(
				Handle,

				&Fields.GroupID,

				&Fields.ResourceStates,
			);
		},

		None => {},
	}

	Host.EmitToRenderer(
		"sky://scm/updateGroup",

		json!({
			"groupHandle": &Fields.GroupHandle,
			"groupId": &Fields.GroupID,
			"providerId": &Fields.ProviderID,
			"resourceStates": Fields.ResourceStates,
			"scmHandle": Fields.SCMHandle,
		}),
	);

	dev_log!(
		"grpc",

		"[SCMGroup] scm_handle={:?} group={} resources={}",

		Fields.SCMHandle,

		Fields.GroupID,

		V!(Fields.ResourceStates.as_array() |> Map(Vec::len) |> Or(0))
	);
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Canonical_Keys_Resolve() {
		let Fields = Resolve(&json!({
			"groupHandle": "7/group-a",
			"providerId": "git",
			"resourceStates": [{ "resourceUri": "file:///a" }],
			"scmHandle": 7,
		}));

		assert_eq!(Fields.SCMHandle, Some(7));

		assert_eq!(Fields.GroupID, "group-a");

		assert_eq!(Fields.ProviderID, "git");

		assert_eq!(Fields.Refusal(), None);

		assert_eq!(Fields.ResourceStates.as_array().map(Vec::len), Some(1));
	}

	#[test]
	fn GroupHandle_Splits_Handle_And_Group() {
		let Fields = Resolve(&json!({ "groupHandle": "12/grp" }));

		assert_eq!(Fields.SCMHandle, Some(12));

		assert_eq!(Fields.GroupID, "grp");

		assert_eq!(Fields.Refusal(), None);
	}

	#[test]
	fn Snake_Case_Fallback_Keys_Resolve() {
		let Fields = Resolve(&json!({
			"group_handle": "3/suffix",
			"group_id": "flat",
			"provider_id": "scm",
			"resource_states": [],
			"scm_handle": 3,
		}));

		assert_eq!(Fields.SCMHandle, Some(3));

		// The `group_handle` suffix wins over the flat `group_id`.
		assert_eq!(Fields.GroupID, "suffix");

		assert_eq!(Fields.ProviderID, "scm");
	}

	#[test]
	fn Flat_Group_Id_Is_Used_When_No_Group_Handle() {
		let Fields = Resolve(&json!({
			"groupId": "flat",
			"providerId": "git",
		}));

		assert_eq!(Fields.SCMHandle, None);

		assert_eq!(Fields.GroupID, "flat");

		assert_eq!(Fields.Refusal(), None);
	}

	#[test]
	fn Missing_Handle_Refuses() {
		let Fields = Resolve(&json!({ "groupHandle": "not-a-number/grp" }));

		assert_eq!(Fields.SCMHandle, None);

		assert_eq!(Fields.Refusal(), Some("Missing_Handle"));
	}

	#[test]
	fn Missing_Group_Refuses() {
		let Fields = Resolve(&json!({ "scmHandle": 3 }));

		assert_eq!(Fields.Refusal(), Some("Missing_Group"));
	}
}
