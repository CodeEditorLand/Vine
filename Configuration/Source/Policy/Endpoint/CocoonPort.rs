//! # Vine::Policy::Endpoint::CocoonPort: default Extension Host port
//!
//! ## Contract
//!
//! - `Const: u16`: default port for the Extension Host gRPC server, read from
//!   `Common::Generated::Endpoint::CocoongRPC_DefaultPort` (`50052`).
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the Extension Host gRPC server.
pub const Const: u16 = Common::Generated::Endpoint::CocoongRPC_DefaultPort;
