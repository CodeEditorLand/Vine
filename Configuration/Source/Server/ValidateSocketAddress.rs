//! Validate a socket address string before binding.
//!
//! ## What this is
//!
//! Checks the address string, parses it, and enforces the selected bind scope.
//!
//! ## Why it exists
//!
//! Parsing and a length cap are not an authorization decision. The defaults are
//! loopback (`[::1]`), so [`Fn`] now refuses a non-loopback address by default;
//! an embedder that really needs a wider bind calls [`FnScoped`] with
//! [`BindScope::Any`] and owns that decision explicitly. Port `0` is a
//! legitimate ephemeral request, not an error.
//!
//! ## What it refuses
//!
//! - An empty, oversize or unparseable address.
//! - A non-loopback address under [`BindScope::Loopback`].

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
pub fn Fn(
	AddressString:&str,

	ServerName:&str,
) -> Result<SocketAddr, VineError> {

	FnScoped(AddressString, ServerName, BindScope::Loopback)
}

/// Parse and validate `AddressString` against `Scope`.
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

	#[test]
	fn ANonLoopbackAddressIsRefusedByDefault() {
		assert!(Fn("0.0.0.0:50051", "MountainService").is_err());

		assert!(Fn("[::]:50051", "MountainService").is_err());
	}

	#[test]
	fn AnExplicitAnyScopeAllowsIt() {
		assert!(
			FnScoped("0.0.0.0:50051", "AirService", BindScope::Any).is_ok()
		);
	}

	#[test]
	fn AnEphemeralPortIsAllowed() {
		assert_eq!(
			Fn("127.0.0.1:0", "AirService").map(|Address| Address.port()).ok(),

			Some(0)
		);
	}

	#[test]
	fn AnEmptyOrOversizeAddressIsRefused() {
		assert!(Fn("", "AirService").is_err());

		assert!(
			Fn(&format!("127.0.0.1:{}", "9".repeat(300)), "AirService")
				.is_err()
		);
	}

	#[test]
	fn AMalformedAddressIsRefused() {
		assert!(Fn("not-an-address", "AirService").is_err());
	}
}
