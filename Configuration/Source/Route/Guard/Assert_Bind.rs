//! # Vine::Route::Guard::Assert_Bind: refuse a disallowed bind
//!
//! ## Contract
//!
//! - `Fn(Address, ServerName, Policy::Struct) -> Result<(), VineError>`:
//!   refuses a bind address the policy does not allow, and a `Remote` policy
//!   while TLS is disabled in the environment.
//!
//! ## Limits
//!
//! - Reads the TLS switch through `Require_TLS::Fn`.

use super::super::Policy;

use super::{Allows_Bind, Require_TLS};

use crate::Error::VineError::Enum as VineError;

/// Refuses a bind address the policy does not allow.
///
/// # Errors
///
/// Returns `VineError::InvalidMessageFormat` for a refused address or
/// `VineError::RPCError` when a `Remote` policy has TLS disabled.
pub fn Fn(
	Address:std::net::SocketAddr,

	ServerName:&str,

	Policy:&Policy::Struct,
) -> Result<(), VineError> {
	if !Allows_Bind::Fn(Policy, Address.ip()) {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} may only bind a loopback address on this route, got {}",
			ServerName, Address
		)));
	}

	Require_TLS::Fn(Policy)
}
