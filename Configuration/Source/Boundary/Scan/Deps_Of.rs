//! # Vine::Boundary::Scan::Deps_Of: forbidden manifest dependencies
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: forbidden dependency names declared under
//!   `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`;
//!   delegates to `Rule::Deps_Of::Fn`.
//!
//! ## Limits
//!
//! - Reads text, not a parsed Cargo manifest.

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {

	crate::Boundary::Rule::Deps_Of::Fn(Manifest)
}
