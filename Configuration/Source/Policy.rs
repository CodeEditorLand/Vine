//! # Vine::Policy: the one home for process-wide transport values
//!
//! ## Contract
//!
//! - Declares the defaults every bind site, client call and server helper
//!   shares: the request timeout, the message ceiling, the connect budget, the
//!   queue and pending ceilings, the ports, the loopback addresses and the
//!   connection timeout.
//! - `MUST` be the only declaration: `Library`, `Server::Constants` and
//!   `Multiplexer` re-export views of these values rather than restating them.
//! - `MaxConnections` and `ConnectionTimeout` are enforced by
//!   `Server::SpawnBindTask::Bind` through `Server::ConnectionLimit::Limit`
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

use std::time::Duration;

/// The request timeout used when a caller passes `0` milliseconds.
pub const RequestTimeoutMs:u64 = 5_000;

/// The largest encoded message either side admits, in bytes.
pub const MaxMessageBytes:usize = 4 * 1024 * 1024;

/// The total wall-clock budget for one connect, including every retry.
pub const ConnectBudget:Duration = Duration::from_secs(30);

/// The outbound queue capacity per multiplexer, in frames.
pub const SinkCapacity:usize = 1024;

/// The largest number of concurrently pending multiplexed requests.
pub const MaxPendingRequests:usize = 4096;

/// The largest number of concurrent inbound reverse-RPC tasks.
pub const MaxReverseTasks:usize = 64;

/// The largest number of concurrent connections a server should admit.
///
/// Enforced by `Server::ConnectionLimit::Limit`, which
/// `Server::SpawnBindTask::Bind` applies to every listener it binds. An
/// embedder that binds its own listener applies it through the same helper.
pub const MaxConnections:usize = 100;

/// How long an accepted connection may wait for a free connection slot before
/// it is refused.
///
/// Enforced by `Server::ConnectionLimit::Limit`, which
/// `Server::SpawnBindTask::Bind` applies to every listener it binds.
pub const ConnectionTimeout:Duration = Duration::from_secs(30);

/// Default port for the MountainService gRPC server.
pub const MountainPort:u16 = 50051;

/// Default port for the Extension Host gRPC server.
pub const CocoonPort:u16 = 50052;

/// Default port for the AirService gRPC server.
pub const AirPort:u16 = 50053;

/// Default Mountain bind address (loopback).
pub const MountainAddress:&str = "[::1]:50051";

/// Default Extension Host bind address (loopback).
pub const CocoonAddress:&str = "[::1]:50052";

/// Default Air bind address (loopback).
pub const AirAddress:&str = "[::1]:50053";

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn TheAddressStringsCarryTheDeclaredPorts() {
		assert_eq!(
			MountainAddress.parse::<std::net::SocketAddr>().unwrap().port(),
			MountainPort
		);

		assert_eq!(
			CocoonAddress.parse::<std::net::SocketAddr>().unwrap().port(),
			CocoonPort
		);

		assert_eq!(
			AirAddress.parse::<std::net::SocketAddr>().unwrap().port(),
			AirPort
		);
	}

	#[test]
	fn EveryDefaultAddressIsLoopback() {
		for Address in [MountainAddress, CocoonAddress, AirAddress] {
			assert!(
				Address
					.parse::<std::net::SocketAddr>()
					.unwrap()
					.ip()
					.is_loopback(),
				"{} is not loopback",
				Address
			);
		}
	}

	#[test]
	fn TheTimeoutIsTheDefaultTheClientUses() {
		assert_eq!(RequestTimeoutMs, 5_000);
	}
}
