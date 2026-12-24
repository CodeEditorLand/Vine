//! # Vine::Server::Notification::SCM::UpdateSCMGroup::Resolved: resolved fields
//!
//! ## Contract
//!
//! - `Struct`: the resolved `update_scm_group` fields, independent of the
//!   host: `SCMHandle`, `GroupHandle`, `ProviderID`, `GroupID`,
//!   `ResourceStates`.
//! - `Refusal::Fn(&self) -> Option<&'static str>`: the refusal reason, or
//!   `None` when the payload is actionable.
//!
//! ## Limits
//!
//! - A row shape plus its refusal predicate; resolution lives in `Resolve`.

/// The resolved `update_scm_group` fields, independent of the host.
#[derive(Clone, Debug, PartialEq)]
pub struct Struct {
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

#[path = "Resolved/Refusal.rs"]
pub mod Refusal;

use serde_json::Value;
