//! # Vine::Policy::Capacity::MaxPendingRequests: pending-request ceiling
//!
//! ## Contract
//!
//! - `Const: usize = 4096`: the largest number of concurrently pending
//!   multiplexed requests.
//!
//! ## Limits
//!
//! - A ceiling; admission refuses once it is reached.

/// The largest number of concurrently pending multiplexed requests.
pub const Const: usize =
	Common::Generated::TransportPolicy::gRPC_MAX_PENDING_REQUESTS;
