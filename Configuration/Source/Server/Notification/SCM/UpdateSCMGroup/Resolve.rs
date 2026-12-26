//! # Vine::Server::Notification::SCM::UpdateSCMGroup::Resolve: resolve the payload
//!
//! ## Contract
//!
//! - `Fn(<Parameter>) -> Resolved::Struct`: resolves `scmHandle`/`scm_handle`
//!   or the `<scm_handle>/<group_id>` prefix of `groupHandle`/`group_handle`,
//!   and `groupId` from that suffix or the flat `groupId`/`group_id`
//!   wire-compat fallback; also carries `providerId`/`provider_id`,
//!   `resourceStates`/`resource_states` and the raw `groupHandle` for the
//!   event.
//!
//! ## Limits
//!
//! - Does not touch the host or validate `resourceStates`.

/// Resolves the `update_scm_group` payload without touching the host.
pub fn Fn(Parameter:&Value) -> Resolved::Struct {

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

	Resolved::Struct {
		SCMHandle:SCMHandle.or(HandleFromString),

		GroupHandle,

		ProviderID,

		GroupID:if !GroupIDFromHandle.is_empty() {
			GroupIDFromHandle
		} else {
			FlatGroupID
		},

		ResourceStates,
	}
}

use serde_json::Value;

use super::Resolved;
