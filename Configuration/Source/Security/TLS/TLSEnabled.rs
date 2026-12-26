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

	match std::env::var(EnableTLSEnv::Const) {
		Ok(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),

				"1" | "true" | "yes" | "on"
			)
		},

		Err(_) => false,
	}
}

use super::super::Env::EnableTLSEnv;
