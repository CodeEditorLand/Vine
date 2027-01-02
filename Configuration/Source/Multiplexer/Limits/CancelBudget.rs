//! # Vine::Multiplexer::State::Limits::CancelBudget: cancel queue budget
//!
//! ## Contract
//!
//! - `Const`: how long a cancellation frame may wait for queue capacity.
//!
//! ## Limits
//!
//! - A budget, not a guarantee of delivery.

/// How long a cancellation frame may wait for queue capacity.
pub(in crate::Multiplexer) const Const: Duration = Duration::from_millis(
	Common::Generated::TransportPolicy::gRPC_CANCEL_BUDGET_MILLISECONDS,
);

use std::time::Duration;
