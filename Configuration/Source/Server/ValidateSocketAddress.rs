//! # Vine::Server::ValidateSocketAddress: validate a socket address before binding
//!
//! ## Contract
//!
//! - `Fn(<AddressString>, <ServerName>) -> Result<SocketAddr, VineError>`:
//!   validates and parses `AddressString` for a loopback-only listener
//!   (`BindScope::Loopback`).
//! - `FnScoped(<AddressString>, <ServerName>, <Scope>) -> Result<SocketAddr,
//!   VineError>`: validates and parses against `Scope`, logging a note for port
//!   `0` and a warning for privileged ports below 1024.
//! - `BindScope`: selects `Loopback` (only `127.0.0.0/8` and `::1`) or `Any`.
//! - `MUST` allow port `0` as an ephemeral request and reject addresses over
//!   256 bytes.
//! - Refuses an empty or oversize address: returns
//!   `VineError::InvalidMessageFormat` (mechanism: `Result`).
//! - Refuses an unparseable address: returns the parse error converted into
//!   `VineError` (mechanism: `Result` and `?`).
//! - Refuses a non-loopback address under `BindScope::Loopback`: returns
//!   `VineError::InvalidMessageFormat` (mechanism: `if` guard).
//!
//! ## Limits
//!
//! - Does not bind or reserve the address; a later bind can still fail.
//! - Does not resolve host names; only numeric `SocketAddr` syntax parses.
//! - Does not treat privileged ports as errors; it only logs a warning.
//! - `Fn` cannot opt into `Any`; callers use `FnScoped`.
//!
//! Because: parsing and a length cap are not an authorization decision, so
//! `Fn` defaults to loopback and `FnScoped` makes a wider bind explicit.

use std::net::SocketAddr;

use crate::{Error::VineError, dev_log};

/// Which addresses a listener may bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindScope {

	/// Only a loopback address (`127.0.0.0/8`, `::1`).
	Loopback,

	/// Any address the operator selected.
	Any,
}

/// Parse and validate `AddressString` for a loopback-only listener.
///
/// # Errors
///
/// Returns `VineError` when the address is empty, longer than 256 bytes,
/// unparseable, or not a loopback address.
pub fn Fn(
	AddressString:&str,

	ServerName:&str,
) -> Result<SocketAddr, VineError> {

	FnScoped(AddressString, ServerName, BindScope::Loopback)
}

/// Parse and validate `AddressString` against `Scope`.
///
/// # Errors
///
/// Returns `VineError` when the address is empty, longer than 256 bytes,
/// unparseable, or non-loopback under `BindScope::Loopback`.
pub fn FnScoped(
	AddressString:&str,

	ServerName:&str,

	Scope:BindScope,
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

	if Scope == BindScope::Loopback && !Address.ip().is_loopback() {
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

#[cfg(test)]
mod Tests {
	use super::*;

	/// Loopback IPv4 and IPv6 addresses are accepted with their port preserved.
	#[test]
	fn LoopbackV4AndV6AreAccepted() {
		assert_eq!(
			Fn("127.0.0.1:50051", "MountainService")
				.map(|Address| Address.port())
				.ok(),

			Some(50051)
		);

		assert!(Fn("[::1]:50051", "MountainService").is_ok());
	}

	/// Non-loopback IPv4 and IPv6 addresses are refused under the default
	/// scope.
	#[test]
	fn ANonLoopbackAddressIsRefusedByDefault() {
		assert!(Fn("0.0.0.0:50051", "MountainService").is_err());

		assert!(Fn("[::]:50051", "MountainService").is_err());
	}

	/// `BindScope::Any` permits a non-loopback address.
	#[test]
	fn AnExplicitAnyScopeAllowsIt() {
		assert!(
			FnScoped("0.0.0.0:50051", "AirService", BindScope::Any).is_ok()
		);
	}

	/// Port `0` is accepted as an ephemeral request and returned unchanged.
	#[test]
	fn AnEphemeralPortIsAllowed() {
		assert_eq!(
			Fn("127.0.0.1:0", "AirService").map(|Address| Address.port()).ok(),

			Some(0)
		);
	}

	/// An empty address and an address over 256 bytes are refused.
	#[test]
	fn AnEmptyOrOversizeAddressIsRefused() {
		assert!(Fn("", "AirService").is_err());

		assert!(
			Fn(&format!("127.0.0.1:{}", "9".repeat(300)), "AirService")
				.is_err()
		);
	}

	/// A non-address string is refused.
	#[test]
	fn AMalformedAddressIsRefused() {
		assert!(Fn("not-an-address", "AirService").is_err());
	}
}
