//! # Vine::Route::PolicyResolve::Profile_Policy: profile to policy
//!
//! ## Contract
//!
//! - `Fn(Profile) -> Option<Policy::Struct>`: maps a build profile name onto
//!   its Vine policy.
//!
//! ## Limits
//!
//! - Returns `None` for an unknown profile or preset.

use super::super::Policy;

use super::super::super::Environment::Table::Profiles;

use super::Policy_By_Name;

/// Maps a build profile name onto its Vine policy.
pub fn Fn(Profile:&str) -> Option<Policy::Struct> {
	Profiles::Const
		.iter()
		.find(|(Name, _)| *Name == Profile)
		.and_then(|(_, Preset)| Policy_By_Name::Fn(Preset))
}
