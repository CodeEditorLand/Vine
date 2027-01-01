//! # Vine::Security::TLS::TLSEnabled: is optional TLS on?
//!
//! ## Contract
//!
//! - `Fn() -> bool`: whether optional TLS is enabled through
//!   `Env::EnableTLSEnv::Const` (`1`/`true`/`yes`/`on`).
//!
//! ## Limits
//!
//! - Reads the environment; does not read certificate files.

/// Whether optional TLS is enabled through `MOUNTAIN_ENABLE_TLS`.
pub fn Fn() -> bool {

	match Hosted::Environment::Read::String(EnableTLSEnv::Const) {
		Some(Value) => Hosted::Text::Truthy::Fn(&Value),

		None => false,
	}
}

use super::super::Env::EnableTLSEnv;
