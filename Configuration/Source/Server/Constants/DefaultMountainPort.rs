//! # Vine::Server::Constants::DefaultMountainPort: Mountain's default port
//!
//! ## Contract
//!
//! - `Const`: default port for the MountainService gRPC server.
//!
//! ## Limits
//!
//! - A view of `Policy::Endpoint::MountainPort::Const`.

/// Default port for the MountainService gRPC server.
///
/// Mountain binds this port and listens for connections from Cocoon and Air.
pub const Const: u16 = crate::Policy::Endpoint::MountainPort::Const;
