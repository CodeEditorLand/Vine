//! # Vine::Server::ConnectionLimit::Incoming::ImplStream: stream delegation
//!
//! ## Contract
//!
//! - Implements `tokio_stream::Stream` by delegating `poll_next` to the inner
//!   boxed stream.
//!
//! ## Limits
//!
//! - Delegates only.

impl Stream for ConnectionLimitIncoming {
	type Item =
		Result<LimitedConnection::ConnectionLimitLimitedConnection, io::Error>;

	fn poll_next(
		self: Pin<&mut Self>,

		Cx: &mut Context<'_>,
	) -> Poll<Option<Self::Item>> {
		self.get_mut().Inner.as_mut().poll_next(Cx)
	}
}

use std::{
	io,
	pin::Pin,
	task::{Context, Poll},
};

use tokio_stream::Stream;

use super::{super::LimitedConnection, ConnectionLimitIncoming};
