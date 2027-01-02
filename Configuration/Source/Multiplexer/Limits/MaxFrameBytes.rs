//! # Vine::Multiplexer::State::Limits::MaxFrameBytes: frame ceiling
//!
//! ## Contract
//!
//! - `Const`: the largest encoded envelope this multiplexer admits.
//!
//! ## Limits
//!
//! - A view of `Policy::Transport::MaxMessageBytes::Const`.

/// The largest encoded envelope this multiplexer admits.
pub(in crate::Multiplexer) const Const: usize =
	crate::Policy::Transport::MaxMessageBytes::Const;
