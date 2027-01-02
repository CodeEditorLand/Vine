//! # Vine::Route::Security::Guard::Require_TLS: refuse a TLS-required plaintext route
//!
//! ## Contract
//!
//! - `Fn(Policy::RoutePolicy) -> Result<(), VineError>`: refuses a
//!   `TLS=Required` policy while TLS is disabled in the environment.
//!
//! ## Limits
//!
//! - Reads `Security::TLS::TLSEnabled::Fn`; does not configure TLS itself.

/// Refuses a `TLS=Required` policy while TLS is disabled in the environment.
///
/// # Errors
///
/// Returns `VineError::RPCError` naming `MOUNTAIN_ENABLE_TLS` when TLS is
/// required but not enabled.
pub fn Fn(Policy: &Policy::RoutePolicy) -> Result<(), VineError> {
	if Policy.TLS == TLS::RouteTLS::Required
		&& !crate::Security::TLS::TLSEnabled::Fn()
	{
		return Err(VineError::RPCError(format!(
			"route transport {:?} requires TLS; set {} to enable it",
			Policy.Transport,
			crate::Security::Env::EnableTLSEnv::Const
		)));
	}

	Ok(())
}

use super::super::{Policy, TLS};
use crate::Error::VineError::ErrorVineError as VineError;
