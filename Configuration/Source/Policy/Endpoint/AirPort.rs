//! # Vine::Policy::Endpoint::AirPort: default Air port
//!
//! ## Contract
//!
//! - `Const: u16 = 50053`: default port for the AirService gRPC server.
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the AirService gRPC server.
pub const Const:u16 = 50053;
