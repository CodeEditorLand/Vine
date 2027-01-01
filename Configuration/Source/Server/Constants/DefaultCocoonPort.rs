//! # Vine::Server::Constants::DefaultCocoonPort: Extension Host's default port
//!
//! ## Contract
//!
//! - `Const`: default port for the Extension Host gRPC server.
//!
//! ## Limits
//!
//! - A view of `Policy::Endpoint::CocoonPort::Const`.

/// Default port for the Extension Host gRPC server.
///
/// The extension host binds this port; Mountain connects as a client.
pub const Const: u16 = crate::Policy::Endpoint::CocoonPort::Const;
