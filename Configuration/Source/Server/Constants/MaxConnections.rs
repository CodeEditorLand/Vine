//! # Vine::Server::Constants::MaxConnections: concurrent connection ceiling
//!
//! ## Contract
//!
//! - `Const`: maximum concurrent connections per server.
//!
//! ## Limits
//!
//! - A view of `Policy::Capacity::MaxConnections::Const`.

/// Maximum concurrent connections per server.
///
/// Enforced by `Server::ConnectionLimit::Limit::Fn`, which
/// `SpawnBindTask::Bind::Fn` applies with this value. An embedder that binds
/// its own listener can wrap it with `ConnectionLimit::Limit::Fn` using this
/// value.
pub const Const: usize = crate::Policy::Capacity::MaxConnections::Const;
