//! # Vine::Server::ConnectionLimit::Limit: wrap a listener with a ceiling
//!
//! ## Contract
//!
//! - `Fn(<Source>, <MaxConnections>, <ConnectionTimeout>) ->
//!   Incoming::ConnectionLimitIncoming`: wraps a `TcpListenerStream` so at most
//!   `MaxConnections` accepted connections are alive at once. A newly accepted
//!   connection waits up to `ConnectionTimeout` for a free slot and is dropped
//!   (closed) when no slot frees in time.
//! - `MUST` release the permit exactly when the connection is dropped.
//!
//! ## Limits
//!
//! - Counts live TCP connections, not concurrent requests.
//! - `MaxConnections = 0` refuses every connection after `ConnectionTimeout`.

/// Wrap a listener stream with the connection ceiling and admission timeout.
pub fn Fn(
	Source: TcpListenerStream,

	MaxConnections: usize,

	ConnectionTimeout: Duration,
) -> Incoming::ConnectionLimitIncoming {
	let Permits = Arc::new(tokio::sync::Semaphore::new(MaxConnections));

	Incoming::ConnectionLimitIncoming {
		Inner: Box::pin(
			Source
				.then(move |Accepted| {
					let Permits = Permits.clone();

					async move {
						match Accepted {
							Ok(Stream_) => {
								// The loopback gRPC session carries many tiny
								// unary frames; Nagle would hold a frame until
								// an ACK or more bytes arrive. Tonic ignores
								// `tcp_nodelay` for `serve_with_incoming`, so
								// set it on each admitted connection here.
								let _ = Stream_.set_nodelay(true);

								match tokio::time::timeout(
									ConnectionTimeout,

									Permits.acquire_owned(),
								)
								.await
								{
									Ok(Ok(Permit)) => {
										Some(Ok(LimitedConnection::ConnectionLimitLimitedConnection {
											Inner:Stream_,

											_Permit:Permit,
										}))
									},

									// The semaphore is owned by this stream, so
									// it is never closed while the stream is
									// alive; refuse fail-closed if it ever is.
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
				.filter_map(|Item| Item),
		),
	}
}

#[cfg(test)]
mod Tests {
	async fn Fixture(
		MaxConnections: usize,

		ConnectionTimeout: Duration,
	) -> (std::net::SocketAddr, Incoming::ConnectionLimitIncoming) {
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

	async fn Admit(
		Source: &mut Incoming::ConnectionLimitIncoming,
	) -> LimitedConnection::ConnectionLimitLimitedConnection {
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
		let (Address, mut Incoming) = Fixture(1, Duration::from_secs(2)).await;

		let _Client = TcpStream::connect(Address).await.expect("first client");

		let First = Admit(&mut Incoming).await;

		assert!(
			First.connect_info().remote_addr.is_some(),
			"the wrapped stream preserves the peer address"
		);

		let _Second = TcpStream::connect(Address).await.expect("second client");

		assert!(
			timeout(Duration::from_millis(100), Incoming.next()).await.is_err(),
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

		assert_eq!(
			timeout(Duration::from_secs(1), Second.read(&mut Byte))
				.await
				.expect("the refused client observes the close")
				.expect("read result"),
			0,
			"a refused connection is closed by the server"
		);

		drop(First);
	}

	use std::time::Duration;

	use tokio::{
		io::AsyncReadExt,
		net::{TcpListener, TcpStream},
		time::timeout,
	};
	use tokio_stream::{StreamExt, wrappers::TcpListenerStream};
	use tonic::transport::server::Connected;

	use super::{
		super::{Incoming, LimitedConnection},
		Fn as Limit,
	};
}

use std::{sync::Arc, time::Duration};

use tokio_stream::{StreamExt, wrappers::TcpListenerStream};

use crate::dev_log;
use super::{Incoming, LimitedConnection};
