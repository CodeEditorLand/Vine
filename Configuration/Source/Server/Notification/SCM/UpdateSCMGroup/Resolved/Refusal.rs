//! # Vine::Server::Notification::SCM::UpdateSCMGroup::Resolved::Refusal: refusal predicate
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<&'static str>`: `Missing_Handle` when no numeric
//!   `scmHandle` resolves and `providerId` is empty, `Missing_Group` when the
//!   resolved group id is empty, otherwise `None`.
//!
//! ## Limits
//!
//! - Does not validate `resourceStates`.

impl Struct {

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

use super::Struct;
