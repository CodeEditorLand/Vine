//! # Vine::Server::Constants::DefaultAirPort: Air's default port
//!
//! ## Contract
//!
//! - `Const`: default port for the AirService gRPC server.
//!
//! ## Limits
//!
//! - A view of `Policy::Endpoint::AirPort::Const`.

/// Default port for the AirService gRPC server.
///
/// Air binds this port; Mountain (and external clients) connect as clients.
pub const Const: u16 = crate::Policy::Endpoint::AirPort::Const;
