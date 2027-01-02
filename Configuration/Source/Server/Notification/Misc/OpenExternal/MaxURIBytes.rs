//! # Vine::Server::Notification::Actions::Misc::OpenExternal::MaxURIBytes: URI length cap
//!
//! ## Contract
//!
//! - `Const`: the longest URI accepted, in bytes.
//!
//! ## Limits
//!
//! - Measured with `str::len`, in bytes.

/// The longest URI accepted, in bytes.
pub const Const: usize = 4096;
