//! # Vine::Server::SpawnBindTask::ServerHandle: a running server handle
//!
//! ## Contract
//!
//! - `Struct`: the address the OS actually bound and the serving task's
//!   completion handle.
//!
//! ## Limits
//!
//! - A value only; readiness means the listener is bound, not that the first
//!   request has been served.

/// A running server: the address it bound and its completion handle.
pub struct Struct {

	/// The address the OS actually bound. With port `0`, this is the assigned
	/// ephemeral port.
	pub Endpoint:SocketAddr,

	/// The serving task. Awaiting it yields the transport result.
	pub Completion:tokio::task::JoinHandle<Result<(), String>>,
}

use std::net::SocketAddr;
