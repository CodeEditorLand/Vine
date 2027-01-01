//! # Vine::Server::Constants::ConnectionTimeout: admission wait ceiling
//!
//! ## Contract
//!
//! - `Const`: how long an accepted connection may wait for a free connection
//!   slot before it is refused.
//!
//! ## Limits
//!
//! - A view of `Policy::Transport::ConnectionTimeout::Const`.

/// How long an accepted connection may wait for a free connection slot before
/// it is refused. Applied by `SpawnBindTask::Bind::Fn` through
/// `ConnectionLimit::Limit::Fn`.
pub const Const: Duration = crate::Policy::Transport::ConnectionTimeout::Const;

use std::time::Duration;
