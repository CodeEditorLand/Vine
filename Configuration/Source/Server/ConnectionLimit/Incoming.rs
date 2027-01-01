//! # Vine::Server::ConnectionLimit::Incoming: the bounded accept stream
//!
//! ## Contract
//!
//! - `ConnectionLimitIncoming`: the connection-limited stream handed to a tonic
//!   `Router`.
//! - `ImplStream`: yields
//!   `Result<LimitedConnection::ConnectionLimitLimitedConnection, io::Error>`.
//!
//! ## Limits
//!
//! - One connection waits for a slot at a time; the kernel backlog holds the
//!   rest.

/// The connection-limited stream handed to a tonic `Router`.
pub struct ConnectionLimitIncoming {
	/// The bounded accept stream.
	pub(in crate::Server::ConnectionLimit) Inner: Pin<
		Box<
			dyn Stream<
					Item = Result<
						LimitedConnection::ConnectionLimitLimitedConnection,
						io::Error,
					>,
				> + Send,
		>,
	>,
}

pub mod ImplStream;

use std::{io, pin::Pin};

use tokio_stream::Stream;

use super::LimitedConnection;
