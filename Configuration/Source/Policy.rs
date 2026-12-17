//! # Vine::Policy: the one home for process-wide transport values
//!
//! ## What this is
//!
//! The defaults every bind site, client call and server helper shares: the
//! request timeout, the message ceiling, the connect budget and the loopback
//! addresses.
//!
//! ## Why it exists
//!
//! The same facts were declared in three places with three different values:
//! `Library::DefaultRequestTimeoutMs` said 15 000 ms while the client used
//! 5 000 ms, and the port numbers appeared both as `Server::Constants` and as
//! address strings in `Library`. A caller could not tell which number was in
//! force. This module is the declaration; the other modules are views of it.
//!
//! ## What it refuses
//!
//! - A second declaration: change a value here and every view follows.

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
pub const MaxConnections:usize = 100;

/// The connection timeout a bind helper should configure.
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
