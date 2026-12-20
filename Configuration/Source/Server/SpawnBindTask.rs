//! # Vine::Server::SpawnBindTask: bind and spawn a tonic gRPC server
//!
//! ## Contract
//!
//! - `Fn(<ServerName>, <Address>, <Router>) -> Result<ServerHandle,
//!   VineError>`: binds `Address` before spawning, logs, spawns
//!   `Router.serve_with_incoming`, and returns the bound `Endpoint` with the
//!   task `Completion`.
//! - `Bind(<Address>) -> Result<(SocketAddr, TcpListenerStream), VineError>`:
//!   binds a non-blocking TCP listener, reads the OS-assigned address, and
//!   registers it with tokio without spawning.
//! - `MUST` report the OS-bound address in `ServerHandle::Endpoint`; with port
//!   `0`, this is the assigned ephemeral port.
//! - Refuses a bind, non-blocking, address-read, or listener-registration
//!   failure: returns `VineError::RPCError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the server task; readiness means the listener is bound,
//!   not that the first request has been served.
//! - Does not implement graceful shutdown; `SpawnBindTaskWithShutdown` does.
//! - Does not retry a failed bind.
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
/// Returns the OS-assigned address and a `TcpListenerStream` ready to serve.
///
/// # Errors
///
/// Returns `VineError::RPCError` when binding, setting non-blocking mode,
/// reading the bound address, or registering the listener with tokio fails.
pub(crate) fn Bind(
	Address:SocketAddr,
) -> Result<(SocketAddr, TcpListenerStream), VineError> {

	// Loopback-only bind assertion: a non-loopback address is refused before
	// any socket is created.
	crate::Security::AssertLoopback(Address, "Vine gRPC server")?;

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

	// The OS-bound address must itself be loopback.
	crate::Security::AssertLoopback(Bound, "Vine gRPC server")?;

	Ok((Bound, TcpListenerStream::new(Listener)))
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Binding a wildcard or LAN address is refused before a listener exists.
	#[test]
	fn BindRefusesNonLoopbackAddress() {
		for Address in ["0.0.0.0:0", "[::]:0", "192.168.1.10:0"] {
			let Result_ = Bind(Address.parse().unwrap());

			assert!(
				Result_.is_err(),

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
/// Returns `VineError::RPCError` when `Bind` fails; the error is returned
/// before any task is spawned.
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

	let Completion = tokio::spawn(async move {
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
	});

	Ok(ServerHandle { Completion, Endpoint })
}

#[cfg(test)]
mod BindTests {
	use super::*;

	/// An ephemeral port bind reports a non-zero port on the requested loopback
	/// IP.
	#[tokio::test]
	async fn BindingAnEphemeralPortReportsTheAssignedPort() {
		let Address = "127.0.0.1:0".parse::<SocketAddr>().expect("address");

		let (Bound, _Incoming) = Bind(Address).expect("binds");

		assert_eq!(Bound.ip().to_string(), "127.0.0.1");

		assert_ne!(Bound.port(), 0);
	}

	/// A second bind of the same address fails while the first listener lives.
	#[tokio::test]
	async fn ASecondBindOfTheSamePortIsRefused() {
		let Address = "127.0.0.1:0".parse::<SocketAddr>().expect("address");

		let (Bound, FirstListener) = Bind(Address).expect("binds");

		// The first listener is still alive, so the port is taken.
		let Second = Bind(Bound);

		assert!(Second.is_err());

		drop(FirstListener);
	}
}
