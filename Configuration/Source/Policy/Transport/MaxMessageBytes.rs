//! # Vine::Policy::Transport::MaxMessageBytes: message ceiling
//!
//! ## Contract
//!
//! - `Const: usize = 4 * 1024 * 1024`: the largest encoded message either side
//!   admits, in bytes.
//!
//! ## Limits
//!
//! - A ceiling; it does not reserve or allocate the bytes.

/// The largest encoded message either side admits, in bytes.
pub const Const: usize =
	Common::Generated::TransportPolicy::gRPC_MAX_MESSAGE_BYTES;
