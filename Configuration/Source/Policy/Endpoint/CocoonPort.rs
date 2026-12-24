//! # Vine::Policy::Endpoint::CocoonPort: default Extension Host port
//!
//! ## Contract
//!
//! - `Const: u16 = 50052`: default port for the Extension Host gRPC server.
//!
//! ## Limits
//!
//! - A default; a caller may bind another port.

/// Default port for the Extension Host gRPC server.
pub const Const:u16 = 50052;
