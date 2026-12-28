//! # Vine::Policy::Transport::RequestTimeoutMs: default request timeout
//!
//! ## Contract
//!
//! - `Const: u64 = 5_000`: the request timeout used when a caller passes `0`
//!   milliseconds.
//!
//! ## Limits
//!
//! - A default, not a ceiling: an explicit non-zero caller value is used as
//!   given.

/// The request timeout used when a caller passes `0` milliseconds.
pub const Const:u64 =
	Common::Generated::TransportPolicy::GRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS;
