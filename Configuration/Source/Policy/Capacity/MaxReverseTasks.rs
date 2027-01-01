//! # Vine::Policy::Capacity::MaxReverseTasks: reverse-RPC task ceiling
//!
//! ## Contract
//!
//! - `Const: usize = 64`: the largest number of concurrent inbound reverse-RPC
//!   tasks.
//!
//! ## Limits
//!
//! - A ceiling; excess requests are refused with overload.

/// The largest number of concurrent inbound reverse-RPC tasks.
pub const Const: usize =
	Common::Generated::TransportPolicy::gRPC_MAX_REVERSE_TASKS;
