//! # Vine::Security::Loopback::AssertLoopback: refuse a non-loopback bind
//!
//! ## Contract
//!
//! - `Fn(<Address>, <ServerName>) -> Result<(), VineError>`: refuses any
//!   non-loopback bind address before a listener is created.
//!
//! ## Limits
//!
//! - Checks the address only; it does not bind.

/// Refuse a bind address that is not loopback.
pub fn Fn(Address: SocketAddr, ServerName: &str) -> Result<(), VineError> {
	if !Address.ip().is_loopback() {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} may only bind a loopback address, got {}",
			ServerName, Address
		)));
	}

	Ok(())
}

use std::net::SocketAddr;

use crate::Error::VineError::ErrorVineError as VineError;
