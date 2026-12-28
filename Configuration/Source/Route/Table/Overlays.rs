//! # Vine::Route::Table::Overlays: overlay -> implied route preset
//!
//! ## Contract
//!
//! - `Const: &[(&str, Option<&str>)]`: `.env.Land.*` overlays -> implied route
//!   preset (`None` for tier-only overlays that leave the route unchanged),
//!   borrowed from the one authored owner
//!   `Common::Domain::Route::Overlays::Const`.
//!
//! ## Limits
//!
//! - A table view only; `PolicyResolve::Overlay_Policy::Fn` reads it.

/// `.env.Land.*` overlays -> implied route preset borrowed from Common.
pub const Const:&[(&str, Option<&str>)] =
	&Common::Domain::Route::Overlays::Const;
