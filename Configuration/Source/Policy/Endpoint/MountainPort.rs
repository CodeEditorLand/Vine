//! # Vine::Policy::Endpoint::MountainPort: default Mountain port
//!
//! ## Contract
//!
//! - `Const: u16`: default port for the MountainService gRPC server, read from
//!   `Common::Generated::Endpoint::MountaingRPC_DefaultPort` (`50051`).
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the MountainService gRPC server.
pub const Const: u16 = Common::Generated::Endpoint::MountaingRPC_DefaultPort;
