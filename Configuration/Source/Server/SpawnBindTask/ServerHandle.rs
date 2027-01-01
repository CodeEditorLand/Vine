//! # Vine::Server::SpawnBindTask::ServerHandle: a running server handle
//!
//! ## Contract
//!
//! - `SpawnBindTaskServerHandle`: the address the OS actually bound and the
//!   serving task's completion handle.
//! - Classification: operational server handle (bound endpoint + task join
//!   handle), not a Container row.
//!
//! ## Limits
//!
//! - A value only; readiness means the listener is bound, not that the first
//!   request has been served.

/// A running server: the address it bound and its completion handle.
pub struct SpawnBindTaskServerHandle {
	/// The address the OS actually bound. With port `0`, this is the assigned
	/// ephemeral port.
	pub Endpoint: SocketAddr,

	/// The serving task. Awaiting it yields the transport result.
	pub Completion: tokio::task::JoinHandle<Result<(), String>>,
}

use std::net::SocketAddr;
