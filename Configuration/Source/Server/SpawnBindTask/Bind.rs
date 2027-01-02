//! # Vine::Server::SpawnBindTask::Bind: bind without spawning
//!
//! ## Contract
//!
//! - `Fn(<Address>) -> Result<(SocketAddr,
//!   ConnectionLimit::Incoming::ConnectionLimitIncoming), VineError>`:
//!   validates `Address` against the resolved route policy
//!   (`Route::Security::Guard::Assert_Bind::Fn`), binds a non-blocking TCP listener,
//!   wraps the accept stream with `ConnectionLimit::Limit::Fn`
//!   (`Server::Constants::MaxConnections::Const` and
//!   `Server::Constants::ConnectionTimeout::Const`), reads the OS-assigned
//!   address, and registers it with tokio without spawning.
//! - Refuses a bind, non-blocking, address-read, or listener-registration
//!   failure with `VineError::RPCError`, and an address the route policy
//!   refuses with `VineError::InvalidMessageFormat`.
//!
//! ## Limits
//!
//! - Does not spawn a server; `SpawnBindTask::Fn` does.

/// Bind `Address` without spawning anything.
///
/// Returns the OS-assigned address and a
/// `ConnectionLimit::Incoming::ConnectionLimitIncoming` ready to serve; at most
/// `Policy::Capacity::MaxConnections::Const` connections are admitted, each
/// waiting at most `Policy::Transport::ConnectionTimeout::Const` for a slot.
///
/// # Errors
///
/// Returns `VineError::InvalidMessageFormat` when the route policy refuses the
/// address, `VineError::RPCError` when a `Remote` policy requires TLS that is
/// disabled or when binding, setting non-blocking mode, reading the bound
/// address, or registering the listener with tokio fails.
pub(crate) fn Fn(
	Address: SocketAddr,
) -> Result<
	(
		SocketAddr,
		crate::Server::ConnectionLimit::Incoming::ConnectionLimitIncoming,
	),
	VineError,
> {
	let Policy = crate::Route::Security::PolicyResolve::Policy_From_Env::Fn();

	// Route-aware bind assertion: a non-loopback address is refused unless the
	// resolved policy is Remote with TLS required and enabled; a Remote policy
	// refuses a plaintext bind.
	crate::Route::Security::Guard::Assert_Bind::Fn(Address, "Vine gRPC server", &Policy)?;

	let Listener = V!(RPC_Formatted(
		std::net::TcpListener::bind(Address),
		"failed to bind {}: {}",
		Address
	))?;

	Listener.set_nonblocking(true).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to make {} non-blocking: {}",
			Address, Error
		))
	})?;

	let Bound = V!(RPC_Error(
		Listener.local_addr(),
		"failed to read the bound address"
	))?;

	let Listener = tokio::net::TcpListener::from_std(Listener).map_err(
		|Error: io::Error| {
			VineError::RPCError(format!(
				"failed to register the listener: {}",
				Error
			))
		},
	)?;

	// The OS-bound address must satisfy the same policy as the requested one.
	crate::Route::Security::Guard::Assert_Bind::Fn(Bound, "Vine gRPC server", &Policy)?;

	Ok((
		Bound,
		crate::Server::ConnectionLimit::Limit::Fn(
			TcpListenerStream::new(Listener),
			crate::Server::Constants::MaxConnections::Const,
			crate::Server::Constants::ConnectionTimeout::Const,
		),
	))
}

use std::{io, net::SocketAddr};

use tokio_stream::wrappers::TcpListenerStream;

use crate::{Error::VineError::ErrorVineError as VineError, dev_log};
