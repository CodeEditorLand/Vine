//! # Vine::Server::SpawnBindTaskWithShutdown: bind and spawn a gRPC server with shutdown
//!
//! ## Contract
//!
//! - `Fn<<S>>(<ServerName>, <Address>, <Router>, <ShutdownSignal>) ->
//!   Result<ServerHandle, VineError>`: binds `Address` through
//!   `SpawnBindTask::Bind` (so the same
//!   `Policy::Capacity::MaxConnections::Const` ceiling and
//!   `Policy::Transport::ConnectionTimeout::Const` admission timeout apply),
//!   spawns `Router.serve_with_incoming_shutdown`, and returns the bound
//!   `Endpoint` with the task `Completion`.
//! - `MUST` stop the serve future when `ShutdownSignal` resolves, yielding the
//!   transport result as `String` in `Completion`.
//! - Refuses a bind failure: returns the `Bind` error before spawning
//!   (`VineError::InvalidMessageFormat` for an address the route policy
//!   refuses, `VineError::RPCError` for a TLS or bind failure; mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not wait for shutdown or for the task; readiness means the listener
//!   is bound, not that the first request has been served.
//! - Does not create a shutdown trigger; the caller supplies the future.
//! - Does not retry a failed bind.

/// Bind and serve `Router` on `Address` until `ShutdownSignal` resolves.
///
/// # Errors
///
/// Returns the `SpawnBindTask::Bind` error (`VineError::InvalidMessageFormat`
/// for an address the route policy refuses, `VineError::RPCError` for a TLS
/// or bind failure); the error is returned before any task is spawned.
pub fn Fn<S>(
	ServerName:String,

	Address:SocketAddr,

	Router:Router,

	ShutdownSignal:S,
) -> Result<ServerHandle::SpawnBindTaskServerHandle, VineError>
where
	S: Future<Output = ()> + Send + 'static, {

	let (Endpoint, Incoming) = crate::Server::SpawnBindTask::Bind::Fn(Address)?;

	dev_log!(
		"grpc",

		"[Vine::Server] Starting {} gRPC server on {} (with shutdown signal)",

		ServerName,

		Endpoint
	);

	Ok(ServerHandle::SpawnBindTaskServerHandle {
		Completion:Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				let Result_ = Router
					.serve_with_incoming_shutdown(Incoming, ShutdownSignal)
					.await;

				match &Result_ {
					Ok(()) => {
						dev_log!(
							"grpc",

							"[Vine::Server] {} server stopped cleanly",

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

				V!(Result_ |> Text)
			},
		)
		.expect("Vine task requires a Tokio runtime"),
		Endpoint,
	})
}

use std::{future::Future, net::SocketAddr};

use tonic::transport::server::Router;

use crate::{
	Error::VineError::ErrorVineError as VineError,
	Server::SpawnBindTask::ServerHandle,
	dev_log,
};
