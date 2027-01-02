//! # Vine::Multiplexer::State::Limits::SinkCapacity: outbound queue capacity
//!
//! ## Contract
//!
//! - `Const`: outbound queue capacity per multiplexer, in frames.
//!
//! ## Limits
//!
//! - A view of `Policy::Capacity::SinkCapacity::Const`; a ceiling, not a memory
//!   guarantee.

/// Outbound queue capacity per multiplexer, in frames. Combined with
/// `MaxFrameBytes` this is the declared worst-case queue residency; it is a
/// ceiling, not a memory guarantee, and a byte-aware admission policy belongs
/// to the transport owner (Mist/Echo).
pub(in crate::Multiplexer) const Const: usize =
	crate::Policy::Capacity::SinkCapacity::Const;
