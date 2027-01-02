//! # Vine::Route::Security::PolicyResolve::Overlay_Policy: overlay to policy
//!
//! ## Contract
//!
//! - `Fn(Overlay) -> Option<Policy::RoutePolicy>`: maps an overlay name onto
//!   the policy of the route it implies (`None` for tier-only overlays).
//!
//! ## Limits
//!
//! - Returns `None` for an unknown overlay or a tier-only overlay.

/// Maps an overlay name onto the policy of the route it implies (`None` for
/// tier-only overlays).
pub fn Fn(Overlay: &str) -> Option<Policy::RoutePolicy> {
	Overlays::Const
		.iter()
		.find(|Row| Row.Name == Overlay)
		.and_then(|Row| Row.Preset)
		.and_then(Policy_By_Name::Fn)
}

use super::{
	super::{super::Environment::Table::Overlays, Policy},
	Policy_By_Name,
};
