//! # Vine::Route::Environment::Table::Overlays: overlay -> implied route preset
//!
//! ## Contract
//!
//! - `Const: &[Overlay]`: `.env.Land.*` overlays -> implied route preset and
//!   flavor/tier delta (`Preset` is `None` for tier-only overlays that leave
//!   the route unchanged), borrowed from the one authored owner
//!   `Common::Domain::Route::Overlays::Const`.
//!
//! ## Limits
//!
//! - A table view only; `Route::Security::PolicyResolve::Overlay_Policy::Fn` reads it.

/// `.env.Land.*` overlays borrowed from Common.
pub const Const: &[Common::Domain::Route::Overlays::Overlay] =
	&Common::Domain::Route::Overlays::Const;
