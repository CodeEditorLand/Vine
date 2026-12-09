//! Spawn a tokio task that serves a tonic gRPC `Router` on a bound listener.
//!
//! ## What this is
//!
//! [`Fn`] binds the listener itself, reports the address that was actually
//! bound, and returns a [`ServerHandle`] with the completion handle.
//!
//! ## Why it exists
//!
//! The old helper spawned a detached task that returned `()`. A bind conflict
//! was logged inside that task, so the caller could not tell a running server
//! from a failed one, and an ephemeral port (`:0`) was never reported back.
//! Binding before spawning makes readiness a value: `Ok(handle)` means the
//! socket is listening.
//!
//! ## What it refuses
//!
//! - A silent bind failure: it is returned to the caller.
//! - A guessed endpoint: [`ServerHandle::Endpoint`] is the OS-assigned address.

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
pub(crate) fn Bind(
	Address:SocketAddr,
) -> Result<(SocketAddr, TcpListenerStream), VineError> {
	let Listener = std::net::TcpListener::bind(Address).map_err(|Error| {
		VineError::RPCError(format!("failed to bind {}: {}", Address, Error))
	})?;

	Listener.set_nonblocking(true).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to make {} non-blocking: {}",
			Address, Error
		))
	})?;

	let Bound = Listener.local_addr().map_err(|Error| {
		VineError::RPCError(format!(
			"failed to read the bound address: {}",
			Error
		))
	})?;

	let Listener = tokio::net::TcpListener::from_std(Listener).map_err(
		|Error:io::Error| {
			VineError::RPCError(format!(
				"failed to register the listener: {}",
				Error
			))
		},
	)?;

	Ok((Bound, TcpListenerStream::new(Listener)))
}

/// Bind and serve `Router` on `Address`, returning the bound endpoint.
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

	Ok(ServerHandle { Endpoint, Completion })
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[tokio::test]
	async fn BindingAnEphemeralPortReportsTheAssignedPort() {
		let Address = "127.0.0.1:0".parse::<SocketAddr>().expect("address");

		let (Bound, _Incoming) = Bind(Address).expect("binds");

		assert_eq!(Bound.ip().to_string(), "127.0.0.1");

		assert_ne!(Bound.port(), 0);
	}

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
