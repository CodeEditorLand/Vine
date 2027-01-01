//! # Vine::Server::ConnectionLimit: bound concurrent server connections
//!
//! ## Contract
//!
//! - `Limit::Fn(<Incoming>, <MaxConnections>, <ConnectionTimeout>) ->
//!   Incoming::ConnectionLimitIncoming`: wraps a `TcpListenerStream` so at most
//!   `MaxConnections` accepted connections are alive at once. A newly accepted
//!   connection waits up to `ConnectionTimeout` for a free slot and is dropped
//!   (closed) when no slot frees in time.
//! - `Incoming::ConnectionLimitIncoming`: the bounded accept stream handed to a
//!   tonic `Router`'s `serve_with_incoming` / `serve_with_incoming_shutdown`.
//! - `LimitedConnection::ConnectionLimitLimitedConnection`: one admitted
//!   connection; holds its slot permit for its lifetime and delegates
//!   `AsyncRead`, `AsyncWrite` and `Connected` (`TcpConnectInfo`) to the inner
//!   `TcpStream`.
//! - `MUST` release the permit exactly when the connection is dropped, so a
//!   closed connection frees its slot for the next accept.
//! - `MUST NOT` change the peer/local address reported to interceptors:
//!   `Connected::connect_info` delegates to the inner `TcpStream`.
//! - `SpawnBindTask::Bind::Fn` applies
//!   `Policy::Capacity::MaxConnections::Const` and
//!   `Policy::Transport::ConnectionTimeout::Const` through this module; an
//!   embedder that builds its own tonic `Server` can wrap its listener the same
//!   way.
//!
//! ## Limits
//!
//! - Counts live TCP connections, not concurrent requests; per-connection
//!   request concurrency stays tonic's `concurrency_limit_per_connection`.
//! - Holds at most one connection waiting for a slot at a time: the next accept
//!   is not polled until the pending one is admitted or refused, and the kernel
//!   backlog holds the rest.
//! - `MaxConnections = 0` refuses every connection after `ConnectionTimeout`.
//!
//! Because: `Policy::Capacity::MaxConnections::Const` and
//! `Policy::Transport::ConnectionTimeout::Const` were declared but unread; a
//! listener that accepts without bound lets a local burst of sockets exhaust
//! file descriptors and tonic tasks.

pub mod Incoming;

pub mod Limit;

pub mod LimitedConnection;
