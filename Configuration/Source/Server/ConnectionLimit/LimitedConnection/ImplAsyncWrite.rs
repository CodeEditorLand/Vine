//! # Vine::Server::ConnectionLimit::LimitedConnection::ImplAsyncWrite: write delegation
//!
//! ## Contract
//!
//! - Implements `AsyncWrite` by delegating `poll_write`, `poll_flush` and
//!   `poll_shutdown` to the inner `TcpStream`.
//!
//! ## Limits
//!
//! - Delegates only; no buffering of its own.

impl AsyncWrite for ConnectionLimitLimitedConnection {
	fn poll_write(
		self: Pin<&mut Self>,

		Cx: &mut Context<'_>,

		Buf: &[u8],
	) -> Poll<io::Result<usize>> {
		Pin::new(&mut self.get_mut().Inner).poll_write(Cx, Buf)
	}

	fn poll_flush(
		self: Pin<&mut Self>,

		Cx: &mut Context<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_flush(Cx)
	}

	fn poll_shutdown(
		self: Pin<&mut Self>,

		Cx: &mut Context<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_shutdown(Cx)
	}
}

use std::{
	io,
	pin::Pin,
	task::{Context, Poll},
};

use tokio::io::AsyncWrite;

use super::ConnectionLimitLimitedConnection;
