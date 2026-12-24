//! # Vine::Policy::Endpoint::MountainPort: default Mountain port
//!
//! ## Contract
//!
//! - `Const: u16 = 50051`: default port for the MountainService gRPC server.
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the MountainService gRPC server.
pub const Const:u16 = 50051;
