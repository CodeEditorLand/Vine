//! # Vine::Multiplexer::State::Limits::NotifyBudget: notification queue budget
//!
//! ## Contract
//!
//! - `Const`: how long a notification may wait for queue capacity.
//!
//! ## Limits
//!
//! - A budget, not a guarantee of delivery.

/// How long a notification may wait for queue capacity.
pub(in crate::Multiplexer) const Const: Duration = Duration::from_millis(
	Common::Generated::TransportPolicy::gRPC_NOTIFY_BUDGET_MILLISECONDS,
);

use std::time::Duration;
