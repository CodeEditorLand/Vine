//! # Vine::Multiplexer::State::Limits::MaxPending: pending-request ceiling
//!
//! ## Contract
//!
//! - `Const`: the largest number of concurrently pending requests.
//!
//! ## Limits
//!
//! - A view of `Policy::Capacity::MaxPendingRequests::Const`.

/// The largest number of concurrently pending requests.
pub(in crate::Multiplexer) const Const: usize =
	crate::Policy::Capacity::MaxPendingRequests::Const;
