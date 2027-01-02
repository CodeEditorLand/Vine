//! # Vine::Server::SpawnBindTask: bind and spawn a tonic gRPC server
//!
//! ## Contract
//!
//! - `Fn(<ServerName>, <Address>, <Router>) ->
//!   Result<ServerHandle::SpawnBindTaskServerHandle, VineError>`: binds
//!   `Address` before spawning, logs, spawns `Router.serve_with_incoming`, and
//!   returns the bound `Endpoint` with the task `Completion`.
//! - `Bind::Fn(<Address>) -> Result<(SocketAddr,
//!   ConnectionLimit::Incoming::ConnectionLimitIncoming), VineError>`:
//!   validates `Address` against the resolved route policy
//!   (`Route::Security::Guard::Assert_Bind::Fn`), binds a non-blocking TCP listener,
//!   wraps the accept stream with `ConnectionLimit::Limit::Fn`
//!   (`Server::Constants::MaxConnections::Const` and
//!   `Server::Constants::ConnectionTimeout::Const`, views of `Policy`), reads
//!   the OS-assigned address, and registers it with tokio without spawning.
//! - `MUST` report the OS-bound address in
//!   `ServerHandle::SpawnBindTaskServerHandle::Endpoint`; with port `0`, this
//!   is the assigned ephemeral port.
//! - `MUST` cap concurrently admitted connections at
//!   `Policy::Capacity::MaxConnections::Const` and drop an accepted connection
//!   that waits longer than `Policy::Transport::ConnectionTimeout::Const` for a
//!   free slot.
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
//!   caller must configure TLS (for example from
//!   `Security::TLS::ServerTLSFromEnv::Fn`).
//!
//! Because: binding before spawning makes readiness a value, so a bind conflict
//! is returned instead of logged inside a detached task and port `0` is
//! reported.

pub mod Bind;

pub mod ServerHandle;

/// Bind and serve `Router` on `Address`, returning the bound endpoint.
///
/// # Errors
///
/// Returns the `Bind::Fn` error (`VineError::InvalidMessageFormat` for an
/// address the route policy refuses, `VineError::RPCError` for a TLS or bind
/// failure); the error is returned before any task is spawned.
pub fn Fn(
	ServerName: String,

	Address: SocketAddr,

	Router: Router,
) -> Result<ServerHandle::SpawnBindTaskServerHandle, VineError> {
	let (Endpoint, Incoming) = Bind::Fn(Address)?;

	dev_log!(
		"grpc",
		"[Vine::Server] Starting {} gRPC server on {}",
		ServerName,
		Endpoint
	);

	Ok(ServerHandle::SpawnBindTaskServerHandle {
		Completion: Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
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
			},
		)
		.expect("Vine task requires a Tokio runtime"),
		Endpoint,
	})
}

#[cfg(test)]
mod Tests {
	/// Binding a wildcard or LAN address is refused before a listener exists.
	#[test]
	fn BindRefusesNonLoopbackAddress() {
		for Address in ["0.0.0.0:0", "[::]:0", "192.168.1.10:0"] {
			assert!(
				Bind::Fn(Address.parse().unwrap()).is_err(),
				"{} must be refused by the loopback bind assertion",
				Address
			);
		}
	}

	/// Binding an ephemeral loopback port succeeds and reports loopback.
	#[tokio::test]
	async fn BindAcceptsLoopbackAddress() {
		let (Bound, _Incoming) = Bind::Fn("127.0.0.1:0".parse().unwrap())
			.expect("loopback bind succeeds");

		assert!(Bound.ip().is_loopback());

		assert_ne!(Bound.port(), 0);
	}

	use super::*;
}

#[cfg(test)]
mod BindTests {
	/// An ephemeral port bind reports a non-zero port on the requested loopback
	/// IP.
	#[tokio::test]
	async fn BindingAnEphemeralPortReportsTheAssignedPort() {
		let (Bound, _Incoming) =
			Bind::Fn("127.0.0.1:0".parse::<SocketAddr>().expect("address"))
				.expect("binds");

		assert_eq!(Bound.ip().to_string(), "127.0.0.1");

		assert_ne!(Bound.port(), 0);
	}

	/// A second bind of the same address fails while the first listener lives.
	#[tokio::test]
	async fn ASecondBindOfTheSamePortIsRefused() {
		let (Bound, FirstListener) =
			Bind::Fn("127.0.0.1:0".parse::<SocketAddr>().expect("address"))
				.expect("binds");

		// The first listener is still alive, so the port is taken.
		let Second = Bind::Fn(Bound);

		assert!(Second.is_err());

		drop(FirstListener);
	}

	use super::*;
}

use std::net::SocketAddr;

use tonic::transport::server::Router;

use crate::{Error::VineError::ErrorVineError as VineError, dev_log};
