//! # Vine::Server::ValidateSocketAddress::FnScoped: validate against a scope
//!
//! ## Contract
//!
//! - `Fn(<AddressString>, <ServerName>, <Scope>) -> Result<SocketAddr,
//!   VineError>`: validates and parses against `Scope`, logging a note for port
//!   `0` and a warning for privileged ports below 1024.
//! - `MUST` allow port `0` as an ephemeral request and reject addresses over
//!   256 bytes.
//! - Refuses an empty or oversize address: returns
//!   `VineError::InvalidMessageFormat`.
//! - Refuses a non-loopback address under
//!   `BindScope::ValidateSocketAddressBindScope::Loopback`.
//!
//! ## Limits
//!
//! - Does not bind or reserve the address; does not resolve host names.

/// Parse and validate `AddressString` against `Scope`.
///
/// # Errors
///
/// Returns `VineError` when the address is empty, longer than 256 bytes,
/// unparseable, or non-loopback under
/// `BindScope::ValidateSocketAddressBindScope::Loopback`.
pub fn Fn(
	AddressString: &str,

	ServerName: &str,

	Scope: BindScope::ValidateSocketAddressBindScope,
) -> Result<SocketAddr, VineError> {
	if AddressString.is_empty() {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} address cannot be empty",
			ServerName
		)));
	}

	if AddressString.len() > 256 {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} address exceeds maximum length (256 characters)",
			ServerName
		)));
	}

	let Address = AddressString.parse::<SocketAddr>()?;

	if Scope == BindScope::ValidateSocketAddressBindScope::Loopback
		&& !Address.ip().is_loopback()
	{
		return Err(VineError::InvalidMessageFormat(format!(
			"{} may only bind a loopback address, got {}",
			ServerName, Address
		)));
	}

	if Address.port() == 0 {
		dev_log!(
			"grpc",
			"[Vine::Server] {} requested an ephemeral port; the bound address \
			 is published after bind",
			ServerName
		);
	} else if Address.port() < 1024 {
		dev_log!(
			"grpc",
			"warn: [Vine::Server] {} using privileged port {}, this may \
			 require elevated privileges",
			ServerName,
			Address.port()
		);
	}

	Ok(Address)
}

use std::net::SocketAddr;

use crate::{Error::VineError::ErrorVineError as VineError, dev_log};
use super::BindScope;
