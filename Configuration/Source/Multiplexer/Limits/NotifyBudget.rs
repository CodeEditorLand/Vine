//! # Vine::Multiplexer::Limits::NotifyBudget: notification queue budget
//!
//! ## Contract
//!
//! - `Const`: how long a notification may wait for queue capacity.
//!
//! ## Limits
//!
//! - A budget, not a guarantee of delivery.

/// How long a notification may wait for queue capacity.
pub(in crate::Multiplexer) const Const:Duration = Duration::from_secs(5);

use std::time::Duration;
