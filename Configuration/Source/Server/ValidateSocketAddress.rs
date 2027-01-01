//! # Vine::Server::ValidateSocketAddress: validate a socket address before binding
//!
//! ## Contract
//!
//! - `Fn(<AddressString>, <ServerName>) -> Result<SocketAddr, VineError>`:
//!   validates and parses `AddressString` for a loopback-only listener
//!   (`BindScope::ValidateSocketAddressBindScope::Loopback`).
//! - `FnScoped::Fn(<AddressString>, <ServerName>, <Scope>) ->
//!   Result<SocketAddr, VineError>`: validates and parses against `Scope`,
//!   logging a note for port `0` and a warning for privileged ports below 1024.
//! - `BindScope`: selects `Loopback` (only `127.0.0.0/8` and `::1`) or `Any`.
//! - `MUST` allow port `0` as an ephemeral request and reject addresses over
//!   256 bytes.
//! - Refuses an empty or oversize address: returns
//!   `VineError::InvalidMessageFormat` (mechanism: `Result`).
//! - Refuses an unparseable address: returns the parse error converted into
//!   `VineError` (mechanism: `Result` and `?`).
//! - Refuses a non-loopback address under
//!   `BindScope::ValidateSocketAddressBindScope::Loopback`: returns
//!   `VineError::InvalidMessageFormat` (mechanism: `if` guard).
//!
//! ## Limits
//!
//! - Does not bind or reserve the address; a later bind can still fail.
//! - Does not resolve host names; only numeric `SocketAddr` syntax parses.
//! - Does not treat privileged ports as errors; it only logs a warning.
//! - `Fn` cannot opt into `Any`; callers use `FnScoped::Fn`.
//!
//! Because: parsing and a length cap are not an authorization decision, so
//! `Fn` defaults to loopback and `FnScoped` makes a wider bind explicit.

pub mod BindScope;

pub mod FnScoped;

/// Parse and validate `AddressString` for a loopback-only listener.
///
/// # Errors
///
/// Returns `VineError` when the address is empty, longer than 256 bytes,
/// unparseable, or not a loopback address.
pub fn Fn(
	AddressString: &str,

	ServerName: &str,
) -> Result<SocketAddr, VineError> {
	FnScoped::Fn(
		AddressString,
		ServerName,
		BindScope::ValidateSocketAddressBindScope::Loopback,
	)
}

#[cfg(test)]
mod Tests {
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
			FnScoped::Fn(
				"0.0.0.0:50051",
				"AirService",
				BindScope::ValidateSocketAddressBindScope::Any
			)
			.is_ok()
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

	use super::*;
}

use std::net::SocketAddr;

use crate::{Error::VineError::ErrorVineError as VineError, dev_log};
