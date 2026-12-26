//! # Vine::Route::Table::Overlays: overlay -> implied route preset
//!
//! ## Contract
//!
//! - `Const: &[(&str, Option<&str>)]`: `.env.Land.*` overlays -> implied route
//!   preset (`None` for tier-only overlays that leave the route unchanged).
//!
//! ## Limits
//!
//! - A table only; `PolicyResolve::Overlay_Policy::Fn` reads it.

/// `.env.Land.*` overlays -> implied route preset (`None` for tier-only
/// overlays that leave the route unchanged).
pub const Const:&[(&str, Option<&str>)] = &[
	("Bundled", Some("Bundled")),

	("Diagnostics", None),

	("Extensions", None),

	("Full", None),

	("Node", None),

	("NodeFirst", None),

	("PostHog", None),

	("Production", None),

	("Production.Node", None),

	("Production.Shim", None),

	("RustOnly", None),

	("Shim", None),

	("Telemetry", None),
];
