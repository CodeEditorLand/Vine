//! # Vine::Server::ConnectionLimit::LimitedConnection::ImplAsyncRead: read delegation
//!
//! ## Contract
//!
//! - Implements `AsyncRead` by delegating `poll_read` to the inner `TcpStream`.
//!
//! ## Limits
//!
//! - Delegates only; no buffering of its own.

impl AsyncRead for ConnectionLimitLimitedConnection {
	fn poll_read(
		self: Pin<&mut Self>,

		Cx: &mut Context<'_>,

		Buf: &mut ReadBuf<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_read(Cx, Buf)
	}
}

use std::{
	io,
	pin::Pin,
	task::{Context, Poll},
};

use tokio::io::{AsyncRead, ReadBuf};

use super::ConnectionLimitLimitedConnection;
