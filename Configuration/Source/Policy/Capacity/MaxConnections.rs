//! # Vine::Policy::Capacity::MaxConnections: connection ceiling
//!
//! ## Contract
//!
//! - `Const: usize = 100`: the largest number of concurrent connections a
//!   server should admit.
//!
//! ## Limits
//!
//! - Enforced by `Server::ConnectionLimit::Limit::Fn`, which
//!   `Server::SpawnBindTask::Bind::Fn` applies to every listener it binds. An
//!   embedder that binds its own listener applies it through the same helper.

/// The largest number of concurrent connections a server should admit.
///
/// Enforced by `Server::ConnectionLimit::Limit::Fn`, which
/// `Server::SpawnBindTask::Bind::Fn` applies to every listener it binds. An
/// embedder that binds its own listener applies it through the same helper.
pub const Const: usize =
	Common::Generated::TransportPolicy::gRPC_MAX_CONNECTIONS;
