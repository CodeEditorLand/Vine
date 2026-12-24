//! # Vine::Boundary::Rule::Deps_Of: forbidden manifest dependencies
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: forbidden dependency names declared under
//!   `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`.
//!
//! ## Limits
//!
//! - Reads text, not a parsed Cargo manifest; a view of
//!   `Common::Boundary::Deps_Of`.

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {
	Common::Boundary::Deps_Of(Manifest)
}
