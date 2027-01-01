//! # Vine::Policy::Endpoint::AirPort: default Air port
//!
//! ## Contract
//!
//! - `Const: u16`: default port for the AirService gRPC server, read from
//!   `Common::Generated::Endpoint::AirgRPC_DefaultPort` (`50053`).
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the AirService gRPC server.
pub const Const: u16 = Common::Generated::Endpoint::AirgRPC_DefaultPort;
