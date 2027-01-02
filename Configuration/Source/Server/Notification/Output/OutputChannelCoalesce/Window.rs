//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Window: the flush delay
//!
//! ## Contract
//!
//! - `Const`: `50 ms`; the maximum delay between the first append of a batch
//!   arriving and its flush.
//!
//! ## Limits
//!
//! - A target latency, not a real-time guarantee: a batch also flushes early at
//!   `Limit::Const::Const` or the item/byte budget, and the scheduler can delay
//!   the task past the window.
//!
//! Because: a short delay lets a `git status` burst accumulate without a
//! human-perceptible scroll lag.

/// Maximum delay between an append arriving and its flush.
pub(crate) const Const: Duration = Duration::from_millis(50);

use std::time::Duration;
