//! # Vine::Route::Security::TLS: TLS requirement for a route
//!
//! ## Contract
//!
//! - `RouteTLS`: `Optional` or `Required`.
//!
//! ## Limits
//!
//! - A classification only; `Guard::Require_TLS::Fn` enforces it.

/// Whether TLS is optional or mandatory for the route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteTLS {
	/// TLS is used when `MOUNTAIN_ENABLE_TLS` enables it.
	Optional,

	/// TLS must be enabled; a plaintext server/client is refused.
	Required,
}
