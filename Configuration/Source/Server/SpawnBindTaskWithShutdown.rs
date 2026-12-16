//! Spawn a tokio task that serves a tonic gRPC `Router` on a bound listener
//! with graceful shutdown signalling.
//!
//! ## What this is
//!
//! Like [`crate::Server::SpawnBindTask::Fn`], but the serve future also stops
//! when `ShutdownSignal` resolves. The listener is bound before the task is
//! spawned, so a bind failure is returned rather than logged inside a detached
//! task.
//!
//! ## What it refuses
//!
//! - A silent bind failure: it is returned to the caller.
//! - A guessed endpoint:
//!   [`crate::Server::SpawnBindTask::ServerHandle::Endpoint`] is the
//!   OS-assigned address.

use std::{future::Future, net::SocketAddr};

use tonic::transport::server::Router;

use crate::{Error::VineError, Server::SpawnBindTask::ServerHandle, dev_log};

/// Bind and serve `Router` on `Address` until `ShutdownSignal` resolves.
pub fn Fn<S>(
	ServerName:String,

	Address:SocketAddr,

	Router:Router,

	ShutdownSignal:S,
) -> Result<ServerHandle, VineError>
where
	S: Future<Output = ()> + Send + 'static, {
	let (Endpoint, Incoming) = crate::Server::SpawnBindTask::Bind(Address)?;

	dev_log!(
		"grpc",
		"[Vine::Server] Starting {} gRPC server on {} (with shutdown signal)",
		ServerName,
		Endpoint
	);

	let Completion = tokio::spawn(async move {
		let Result_ =
			Router.serve_with_incoming_shutdown(Incoming, ShutdownSignal).await;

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

		Result_.map_err(|Error| Error.to_string())
	});

	Ok(ServerHandle { Endpoint, Completion })
}
