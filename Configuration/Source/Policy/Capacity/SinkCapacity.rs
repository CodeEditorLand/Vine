//! # Vine::Policy::Capacity::SinkCapacity: outbound queue capacity
//!
//! ## Contract
//!
//! - `Const: usize = 1024`: the outbound queue capacity per multiplexer, in
//!   frames.
//!
//! ## Limits
//!
//! - A ceiling, not a memory guarantee.

/// The outbound queue capacity per multiplexer, in frames.
pub const Const:usize =
	Common::Generated::TransportPolicy::GRPC_SINK_CAPACITY;
