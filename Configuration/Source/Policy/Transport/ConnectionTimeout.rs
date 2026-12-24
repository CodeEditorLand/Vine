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

use std::time::Duration;

/// How long an accepted connection may wait for a free connection slot before
/// it is refused.
///
/// Enforced by `Server::ConnectionLimit::Limit::Fn`, which
/// `Server::SpawnBindTask::Bind::Fn` applies to every listener it binds.
pub const Const:Duration = Duration::from_secs(30);
