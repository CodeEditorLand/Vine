//! # Vine::Server::ConnectionLimit: bound concurrent server connections
//!
//! ## Contract
//!
//! - `Limit(<Incoming>, <MaxConnections>, <ConnectionTimeout>) -> Incoming`:
//!   wraps a `TcpListenerStream` so at most `MaxConnections` accepted
//!   connections are alive at once. A newly accepted connection waits up to
//!   `ConnectionTimeout` for a free slot and is dropped (closed) when no slot
//!   frees in time.
//! - `Incoming`: the bounded accept stream handed to a tonic `Router`'s
//!   `serve_with_incoming` / `serve_with_incoming_shutdown`.
//! - `LimitedConnection`: one admitted connection; holds its slot permit for
//!   its lifetime and delegates `AsyncRead`, `AsyncWrite` and `Connected`
//!   (`TcpConnectInfo`) to the inner `TcpStream`.
//! - `MUST` release the permit exactly when the connection is dropped, so a
//!   closed connection frees its slot for the next accept.
//! - `MUST NOT` change the peer/local address reported to interceptors:
//!   `Connected::connect_info` delegates to the inner `TcpStream`.
//! - `SpawnBindTask::Bind` applies `Policy::MaxConnections` and
//!   `Policy::ConnectionTimeout` through this module; an embedder that builds
//!   its own tonic `Server` can wrap its listener the same way.
//!
//! ## Limits
//!
//! - Counts live TCP connections, not concurrent requests; per-connection
//!   request concurrency stays tonic's `concurrency_limit_per_connection`.
//! - Holds at most one connection waiting for a slot at a time: the next
//!   accept is not polled until the pending one is admitted or refused, and
//!   the kernel backlog holds the rest.
//! - `MaxConnections = 0` refuses every connection after `ConnectionTimeout`.
//!
//! Because: `Policy::MaxConnections` and `Policy::ConnectionTimeout` were
//! declared but unread; a listener that accepts without bound lets a local
//! burst of sockets exhaust file descriptors and tonic tasks.

use std::{
	io,
	pin::Pin,
	sync::Arc,
	task::{Context, Poll},
	time::Duration,
};

use tokio::{
	io::{AsyncRead, AsyncWrite, ReadBuf},
	net::TcpStream,
	sync::{OwnedSemaphorePermit, Semaphore},
};

use tokio_stream::{Stream, StreamExt, wrappers::TcpListenerStream};

use tonic::transport::server::{Connected, TcpConnectInfo};

use crate::dev_log;

/// One admitted TCP connection that owns a connection slot until dropped.
pub struct LimitedConnection {

	/// The accepted stream.
	Inner:TcpStream,

	/// The connection slot; dropping it frees the slot for the next accept.
	_Permit:OwnedSemaphorePermit,
}

impl AsyncRead for LimitedConnection {

	fn poll_read(
		self:Pin<&mut Self>,

		Cx:&mut Context<'_>,

		Buf:&mut ReadBuf<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_read(Cx, Buf)
	}
}

impl AsyncWrite for LimitedConnection {

	fn poll_write(
		self:Pin<&mut Self>,

		Cx:&mut Context<'_>,

		Buf:&[u8],
	) -> Poll<io::Result<usize>> {
		Pin::new(&mut self.get_mut().Inner).poll_write(Cx, Buf)
	}

	fn poll_flush(
		self:Pin<&mut Self>,

		Cx:&mut Context<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_flush(Cx)
	}

	fn poll_shutdown(
		self:Pin<&mut Self>,

		Cx:&mut Context<'_>,
	) -> Poll<io::Result<()>> {
		Pin::new(&mut self.get_mut().Inner).poll_shutdown(Cx)
	}
}

impl Connected for LimitedConnection {

	type ConnectInfo = TcpConnectInfo;

	fn connect_info(&self) -> Self::ConnectInfo {
		Connected::connect_info(&self.Inner)
	}
}

/// The connection-limited stream handed to a tonic `Router`.
pub struct Incoming {

	/// The bounded accept stream.
	Inner:Pin<Box<dyn Stream<Item = Result<LimitedConnection, io::Error>> + Send>>,
}

impl Stream for Incoming {

	type Item = Result<LimitedConnection, io::Error>;

	fn poll_next(
		self:Pin<&mut Self>,

		Cx:&mut Context<'_>,
	) -> Poll<Option<Self::Item>> {
		self.get_mut().Inner.as_mut().poll_next(Cx)
	}
}

/// Wrap a listener stream with the connection ceiling and admission timeout.
pub fn Limit(
	Source:TcpListenerStream,

	MaxConnections:usize,

	ConnectionTimeout:Duration,
) -> Incoming {

	let Permits = Arc::new(Semaphore::new(MaxConnections));

	let Limited = Source
		.then(move |Accepted| {
			let Permits = Permits.clone();

			async move {
				match Accepted {
					Ok(Stream_) => {
						match tokio::time::timeout(
							ConnectionTimeout,

							Permits.acquire_owned(),
						)
						.await
						{
							Ok(Ok(Permit)) => {
								Some(Ok(LimitedConnection {
									Inner:Stream_,

									_Permit:Permit,
								}))
							},

							// The semaphore is owned by this stream, so it is
							// never closed while the stream is alive; refuse
							// fail-closed if it ever is.
							Ok(Err(_)) => None,

							Err(_) => {
								dev_log!(
									"grpc",

									"warn: [Vine::Server] refusing a connection: \
									 {} connection(s) are active and no slot freed \
									 within {:?}",
									MaxConnections,

									ConnectionTimeout
								);

								None
							},
						}
					},

					Err(Error) => Some(Err(Error)),
				}
			}
		})
		.filter_map(|Item| Item);

	Incoming { Inner:Box::pin(Limited) }
}

#[cfg(test)]
mod Tests {
	use std::time::Duration;

	use tokio::{
		io::AsyncReadExt,
		net::{TcpListener, TcpStream},
		time::timeout,
	};

	use tokio_stream::StreamExt;

	use super::*;

	async fn Fixture(
		MaxConnections:usize,

		ConnectionTimeout:Duration,
	) -> (std::net::SocketAddr, Incoming) {

		let Listener =
			TcpListener::bind("127.0.0.1:0").await.expect("bind loopback");

		let Address = Listener.local_addr().expect("bound address");

		(
			Address,

			Limit(
				TcpListenerStream::new(Listener),

				MaxConnections,

				ConnectionTimeout,
			),
		)
	}

	async fn Admit(Source:&mut Incoming) -> LimitedConnection {

		timeout(Duration::from_secs(2), Source.next())
			.await
			.expect("a connection is admitted in time")
			.expect("the stream still yields")
			.expect("the accepted connection is readable")
	}

	/// At most `MaxConnections` connections are admitted; a slot freed by a
	/// dropped connection admits the next one.
	#[tokio::test]
	async fn TheLimitAdmitsOnlyMaxConnections() {

		let (Address, mut Incoming) =
			Fixture(1, Duration::from_secs(2)).await;

		let _Client = TcpStream::connect(Address).await.expect("first client");

		let First = Admit(&mut Incoming).await;

		assert!(
			First.connect_info().remote_addr.is_some(),

			"the wrapped stream preserves the peer address"
		);

		let _Second =
			TcpStream::connect(Address).await.expect("second client");

		assert!(
			timeout(Duration::from_millis(100), Incoming.next())
				.await
				.is_err(),

			"a second connection must not be admitted while the first is live"
		);

		drop(First);

		let _Third = TcpStream::connect(Address).await.expect("third client");

		let _Admitted = Admit(&mut Incoming).await;
	}

	/// A connection that waits longer than `ConnectionTimeout` for a slot is
	/// closed, not queued forever.
	#[tokio::test]
	async fn AConnectionPastTheTimeoutIsRefused() {

		let (Address, mut Incoming) =
			Fixture(1, Duration::from_millis(50)).await;

		let _Client = TcpStream::connect(Address).await.expect("first client");

		let First = Admit(&mut Incoming).await;

		let mut Second =
			TcpStream::connect(Address).await.expect("second client");

		// Drive the stream: it accepts the second connection, waits 50 ms for
		// a slot, then drops it and waits for the next accept.
		let Outcome = timeout(Duration::from_secs(1), Incoming.next()).await;

		assert!(Outcome.is_err(), "no slot freed, so nothing is admitted");

		let mut Byte = [0u8; 1];

		let Read = timeout(Duration::from_secs(1), Second.read(&mut Byte))
			.await
			.expect("the refused client observes the close")
			.expect("read result");

		assert_eq!(Read, 0, "a refused connection is closed by the server");

		drop(First);
	}
}
