//! # Client::State::Shared::Retry::Ceiling: the backoff ceiling
//!
//! ## Contract
//!
//! - `Const: u64 = 5000`: cap in milliseconds on the doubling retry delay.
//! - `MUST NOT` let the delay grow past this: `ConnectToSideCar` applies
//!   `.min(Ceiling::Const)` and then clamps to the remaining budget.
//!
//! ## Limits
//!
//! - Does not cap the total connect time;
//!   `Policy::Transport::ConnectBudget::Const` owns that.

/// Backoff ceiling in milliseconds.
pub const Const: u64 = 5000;

use std::time::Duration;
