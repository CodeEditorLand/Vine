//! # Vine::Route::PolicyResolve::Overlay_Policy: overlay to policy
//!
//! ## Contract
//!
//! - `Fn(Overlay) -> Option<Policy::Struct>`: maps an overlay name onto the
//!   policy of the route it implies (`None` for tier-only overlays).
//!
//! ## Limits
//!
//! - Returns `None` for an unknown overlay or a tier-only overlay.

/// Maps an overlay name onto the policy of the route it implies (`None` for
/// tier-only overlays).
pub fn Fn(Overlay:&str) -> Option<Policy::Struct> {
	Overlays::Const
		.iter()
		.find(|(Name, _)| *Name == Overlay)
		.and_then(|(_, Preset)| *Preset)
		.and_then(Policy_By_Name::Fn)
}

use super::super::Policy;

use super::super::super::Environment::Table::Overlays;

use super::Policy_By_Name;
