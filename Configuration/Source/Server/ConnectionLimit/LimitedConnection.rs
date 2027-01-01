//! # Vine::Server::ConnectionLimit::LimitedConnection: one admitted connection
//!
//! ## Contract
//!
//! - `ConnectionLimitLimitedConnection`: one admitted TCP connection that owns
//!   a connection slot until dropped; `Inner` is the accepted stream and
//!   `_Permit` frees the slot on drop.
//! - `ImplAsyncRead`, `ImplAsyncWrite`, `ImplConnected`: delegate to the inner
//!   `TcpStream`.
//!
//! ## Limits
//!
//! - Holds one permit for its lifetime; dropping it frees the slot.

/// One admitted TCP connection that owns a connection slot until dropped.
pub struct ConnectionLimitLimitedConnection {
	/// The accepted stream.
	pub(in crate::Server::ConnectionLimit) Inner: TcpStream,

	/// The connection slot; dropping it frees the slot for the next accept.
	pub(in crate::Server::ConnectionLimit) _Permit: OwnedSemaphorePermit,
}

pub mod ImplAsyncRead;

pub mod ImplAsyncWrite;

pub mod ImplConnected;

use tokio::{net::TcpStream, sync::OwnedSemaphorePermit};
