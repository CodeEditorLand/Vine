//! # Vine::Policy: the one home for process-wide transport values
//!
//! ## Contract
//!
//! - Declares the defaults every bind site, client call and server helper
//!   shares: `Transport::RequestTimeoutMs`, `Transport::MaxMessageBytes`,
//!   `Transport::ConnectBudget`, `Transport::ConnectionTimeout`,
//!   `Capacity::SinkCapacity`, `Capacity::MaxPendingRequests`,
//!   `Capacity::MaxReverseTasks`, `Capacity::MaxConnections`,
//!   `Endpoint::MountainPort`, `Endpoint::CocoonPort`, `Endpoint::AirPort`,
//!   `Endpoint::MountainAddress`, `Endpoint::CocoonAddress` and
//!   `Endpoint::AirAddress`.
//! - `MUST` be the only declaration: `Library`, `Server::Constants` and
//!   `Multiplexer` re-export views of these values rather than restating them.
//! - `Capacity::MaxConnections` and `Transport::ConnectionTimeout` are enforced
//!   by `Server::SpawnBindTask::Bind::Fn` through
//!   `Server::ConnectionLimit::Limit::Fn`
//!   (the values reach it through the `Server::Constants` views).
//!
//! ## Limits
//!
//! - Declarations only: nothing here enforces a value; the consumer named in
//!   each doc applies it.
//!
//! Because: the same facts were declared in three places with different values
//! (`Rest::DefaultRequestTimeoutMs` said 15 000 ms while the client used
//! 5 000 ms, and the port numbers appeared both as `Server::Constants` and as
//! address strings in `Rest`), so a caller could not tell which number was in
//! force.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capacity;

pub mod Endpoint;

pub mod Transport;

#[cfg(test)]
mod Test;
