//! # Vine::Server::SpawnBindTask: bind and spawn a tonic gRPC server
//!
//! ## Contract
//!
//! - `Fn(<ServerName>, <Address>, <Router>) -> Result<ServerHandle,
//!   VineError>`: binds `Address` before spawning, logs, spawns
//!   `Router.serve_with_incoming`, and returns the bound `Endpoint` with the
//!   task `Completion`.
//! - `Bind(<Address>) -> Result<(SocketAddr, ConnectionLimit::Incoming),
//!   VineError>`: validates `Address` against the resolved route policy
//!   (`Route::Assert_Bind`), binds a non-blocking TCP listener, wraps the
//!   accept stream with `ConnectionLimit::Limit`
//!   (`Server::Constants::MaxConnections` and
//!   `Server::Constants::ConnectionTimeout`, views of `Policy`), reads the
//!   OS-assigned address, and registers it with tokio without spawning.
//! - `MUST` report the OS-bound address in `ServerHandle::Endpoint`; with port
//!   `0`, this is the assigned ephemeral port.
//! - `MUST` cap concurrently admitted connections at `Policy::MaxConnections`
//!   and drop an accepted connection that waits longer than
//!   `Policy::ConnectionTimeout` for a free slot.
//! - Refuses a bind, non-blocking, address-read, or listener-registration
//!   failure with `VineError::RPCError`, and an address the route policy
//!   refuses with `VineError::InvalidMessageFormat` (or `VineError::RPCError`
//!   when a `Remote` policy requires TLS that is disabled); mechanism:
//!   `Result`.
//!
//! ## Limits
//!
//! - Does not wait for the server task; readiness means the listener is bound,
//!   not that the first request has been served.
//! - Does not implement graceful shutdown; `SpawnBindTaskWithShutdown` does.
//! - Does not retry a failed bind.
//! - Does not apply the auth interceptor or message-size limits; those are
//!   configured on the services before they are added to `Router`.
//! - Does not inspect `Router` for TLS configuration: on a `Remote` route the
//!   caller must configure TLS (for example from `Security::ServerTLSFromEnv`).
//!
//! Because: binding before spawning makes readiness a value, so a bind conflict
//! is returned instead of logged inside a detached task and port `0` is
//! reported.

use std::{io, net::SocketAddr};

use tokio_stream::wrappers::TcpListenerStream;
use tonic::transport::server::Router;

use crate::{Error::VineError, dev_log};

/// A running server: the address it bound and its completion handle.
pub struct ServerHandle {
	/// The address the OS actually bound. With port `0`, this is the assigned
	/// ephemeral port.
	pub Endpoint:SocketAddr,

	/// The serving task. Awaiting it yields the transport result.
	pub Completion:tokio::task::JoinHandle<Result<(), String>>,
}

/// Bind `Address` without spawning anything.
///
/// Returns the OS-assigned address and a `ConnectionLimit::Incoming` ready to
/// serve; at most `Policy::MaxConnections` connections are admitted, each
/// waiting at most `Policy::ConnectionTimeout` for a slot.
///
/// # Errors
///
/// Returns `VineError::InvalidMessageFormat` when the route policy refuses the
/// address, `VineError::RPCError` when a `Remote` policy requires TLS that is
/// disabled or when binding, setting non-blocking mode, reading the bound
/// address, or registering the listener with tokio fails.
pub(crate) fn Bind(
	Address:SocketAddr,
) -> Result<(SocketAddr, crate::Server::ConnectionLimit::Incoming), VineError> {
	let Policy = crate::Route::Policy_From_Env();

	// Route-aware bind assertion: a non-loopback address is refused unless the
	// resolved policy is Remote with TLS required and enabled; a Remote policy
	// refuses a plaintext bind.
	crate::Route::Assert_Bind(Address, "Vine gRPC server", &Policy)?;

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
		|Error:io::Error| {
			VineError::RPCError(format!(
				"failed to register the listener: {}",
				Error
			))
		},
	)?;

	// The OS-bound address must satisfy the same policy as the requested one.
	crate::Route::Assert_Bind(Bound, "Vine gRPC server", &Policy)?;

	Ok((
		Bound,
		crate::Server::ConnectionLimit::Limit(
			TcpListenerStream::new(Listener),
			crate::Server::Constants::MaxConnections,
			crate::Server::Constants::ConnectionTimeout,
		),
	))
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Binding a wildcard or LAN address is refused before a listener exists.
	#[test]
	fn BindRefusesNonLoopbackAddress() {
		for Address in ["0.0.0.0:0", "[::]:0", "192.168.1.10:0"] {
			assert!(
				Bind(Address.parse().unwrap()).is_err(),
				"{} must be refused by the loopback bind assertion",
				Address
			);
		}
	}

	/// Binding an ephemeral loopback port succeeds and reports loopback.
	#[tokio::test]
	async fn BindAcceptsLoopbackAddress() {
		let (Bound, _Incoming) = Bind("127.0.0.1:0".parse().unwrap())
			.expect("loopback bind succeeds");

		assert!(Bound.ip().is_loopback());

		assert_ne!(Bound.port(), 0);
	}
}

/// Bind and serve `Router` on `Address`, returning the bound endpoint.
///
/// # Errors
///
/// Returns the `Bind` error (`VineError::InvalidMessageFormat` for an address
/// the route policy refuses, `VineError::RPCError` for a TLS or bind failure);
/// the error is returned before any task is spawned.
pub fn Fn(
	ServerName:String,

	Address:SocketAddr,

	Router:Router,
) -> Result<ServerHandle, VineError> {
	let (Endpoint, Incoming) = Bind(Address)?;

	dev_log!(
		"grpc",
		"[Vine::Server] Starting {} gRPC server on {}",
		ServerName,
		Endpoint
	);

	Ok(ServerHandle {
		Completion:tokio::spawn(async move {
			let Result_ = Router.serve_with_incoming(Incoming).await;

			match &Result_ {
				Ok(()) => {
					dev_log!(
						"grpc",
						"[Vine::Server] {} server shut down gracefully",
						ServerName
					);
				},

				Err(Error) => {
					dev_log!(
						"grpc",
						"error: [Vine::Server] {} gRPC server error: {}",
						ServerName,
						Error
					);
				},
			}

			Result_.map_err(|Error| Error.to_string())
		}),
		Endpoint,
	})
}

#[cfg(test)]
mod BindTests {
	use super::*;

	/// An ephemeral port bind reports a non-zero port on the requested loopback
	/// IP.
	#[tokio::test]
	async fn BindingAnEphemeralPortReportsTheAssignedPort() {
		let (Bound, _Incoming) =
			Bind("127.0.0.1:0".parse::<SocketAddr>().expect("address"))
				.expect("binds");

		assert_eq!(Bound.ip().to_string(), "127.0.0.1");

		assert_ne!(Bound.port(), 0);
	}

	/// A second bind of the same address fails while the first listener lives.
	#[tokio::test]
	async fn ASecondBindOfTheSamePortIsRefused() {
		let (Bound, FirstListener) =
			Bind("127.0.0.1:0".parse::<SocketAddr>().expect("address"))
				.expect("binds");

		// The first listener is still alive, so the port is taken.
		let Second = Bind(Bound);

		assert!(Second.is_err());

		drop(FirstListener);
	}
}
