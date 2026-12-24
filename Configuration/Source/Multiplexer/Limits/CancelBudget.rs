//! # Vine::Multiplexer::Limits::CancelBudget: cancel queue budget
//!
//! ## Contract
//!
//! - `Const`: how long a cancellation frame may wait for queue capacity.
//!
//! ## Limits
//!
//! - A budget, not a guarantee of delivery.

use std::time::Duration;

/// How long a cancellation frame may wait for queue capacity.
pub(in crate::Multiplexer) const Const:Duration = Duration::from_secs(1);
