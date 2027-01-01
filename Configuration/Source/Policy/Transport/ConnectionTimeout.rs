//! # Vine::Policy::Transport::ConnectionTimeout: slot-wait ceiling
//!
//! ## Contract
//!
//! - `Const: Duration = Duration::from_secs(30)`: how long an accepted
//!   connection may wait for a free connection slot before it is refused.
//!
//! ## Limits
//!
//! - Enforced by `Server::ConnectionLimit::Limit::Fn`, which
//!   `Server::SpawnBindTask::Bind::Fn` applies to every listener it binds.

/// How long an accepted connection may wait for a free connection slot before
/// it is refused.
///
/// Enforced by `Server::ConnectionLimit::Limit::Fn`, which
/// `Server::SpawnBindTask::Bind::Fn` applies to every listener it binds.
pub const Const: Duration = Duration::from_millis(
	Common::Generated::TransportPolicy::gRPC_CONNECTION_TIMEOUT_MILLISECONDS,
);

use std::time::Duration;
