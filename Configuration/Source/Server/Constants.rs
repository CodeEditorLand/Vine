//! # Vine::Server::Constants: default configuration constants
//!
//! ## Contract
//!
//! - The one table of defaults every Vine bind site shares: Mountain / Cocoon /
//!   Air ports, max connections, connection timeout and the 4 MB message-size
//!   cap, all views of `crate::Policy`.
//! - `MUST` stay a view: changing a value in `Policy` changes it here.
//!
//! ## Limits
//!
//! - Nothing at this level: it is a constant table; bind sites apply the values
//!   through tonic's service-wrapper limits.
//! - No constant here is read inside the tree today; they exist for bind sites
//!   to adopt.
//!
//! Because: six constants share this file as the documented exception to
//! one-definition-per-file for a table of defaults.

use std::time::Duration;

/// Default port for the MountainService gRPC server.
///
/// Mountain binds this port and listens for connections from Cocoon and Air.
pub const DefaultMountainPort:u16 = crate::Policy::MountainPort;

/// Default port for the Extension Host gRPC server.
///
/// The extension host binds this port; Mountain connects as a client.
pub const DefaultCocoonPort:u16 = crate::Policy::CocoonPort;

/// Default port for the AirService gRPC server.
///
/// Air binds this port; Mountain (and external clients) connect as clients.
pub const DefaultAirPort:u16 = crate::Policy::AirPort;

/// Maximum concurrent connections per server. Tonic does not directly enforce
/// this today; the constant is exposed so the embedder can apply it via
/// `tower::limit::ConcurrencyLimitLayer` if needed.
pub const MaxConnections:usize = crate::Policy::MaxConnections;

/// Default connection timeout used by the bind helper when configuring the
/// underlying tonic Server.
pub const ConnectionTimeout:Duration = crate::Policy::ConnectionTimeout;

/// Default message size limit (4 MB).
///
/// A view of [`crate::Policy::MaxMessageBytes`]. Apply this to every service
/// wrapper via `.max_decoding_message_size()` /
/// `.max_encoding_message_size()` before `add_service` so unary calls fail fast
/// for oversized payloads.
pub const MaxMessageSize:usize = crate::Policy::MaxMessageBytes;
