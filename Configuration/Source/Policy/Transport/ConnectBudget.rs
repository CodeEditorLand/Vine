//! # Vine::Policy::Transport::ConnectBudget: total connect budget
//!
//! ## Contract
//!
//! - `Const: Duration = Duration::from_secs(30)`: the total wall-clock budget
//!   for one connect, including every retry.
//!
//! ## Limits
//!
//! - A budget, not a guarantee that a reconnect succeeds.

use std::time::Duration;

/// The total wall-clock budget for one connect, including every retry.
pub const Const:Duration = Duration::from_secs(30);
