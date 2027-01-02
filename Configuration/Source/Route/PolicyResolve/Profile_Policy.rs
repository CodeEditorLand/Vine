//! # Vine::Route::Security::PolicyResolve::Profile_Policy: profile to policy
//!
//! ## Contract
//!
//! - `Fn(Profile) -> Option<Policy::RoutePolicy>`: maps a build profile name
//!   onto its Vine policy.
//!
//! ## Limits
//!
//! - Returns `None` for an unknown profile or preset.

/// Maps a build profile name onto its Vine policy.
pub fn Fn(Profile: &str) -> Option<Policy::RoutePolicy> {
	Profiles::Const
		.iter()
		.find(|(Name, _)| *Name == Profile)
		.and_then(|(_, Preset)| Policy_By_Name::Fn(Preset))
}

use super::{
	super::{super::Environment::Table::Profiles, Policy},
	Policy_By_Name,
};
