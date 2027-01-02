//! # Vine::Multiplexer::State::Limits::MaxReverseTasks: reverse-task ceiling
//!
//! ## Contract
//!
//! - `Const`: the largest number of concurrently executing inbound reverse-RPC
//!   requests.
//!
//! ## Limits
//!
//! - A view of `Policy::Capacity::MaxReverseTasks::Const`.

/// The largest number of concurrently executing inbound reverse-RPC requests.
pub(in crate::Multiplexer) const Const: usize =
	crate::Policy::Capacity::MaxReverseTasks::Const;
