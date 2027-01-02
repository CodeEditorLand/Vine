//! # Vine::Multiplexer::State::Limits: queue, pending and budget ceilings
//!
//! ## Contract
//!
//! - Declares `CancelBudget`, `MaxFrameBytes`, `MaxPending`, `MaxReverseTasks`,
//!   `NotifyBudget` and `SinkCapacity`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

#[path = "Limits/CancelBudget.rs"]
pub mod CancelBudget;

#[path = "Limits/MaxFrameBytes.rs"]
pub mod MaxFrameBytes;

#[path = "Limits/MaxPending.rs"]
pub mod MaxPending;

#[path = "Limits/MaxReverseTasks.rs"]
pub mod MaxReverseTasks;

#[path = "Limits/NotifyBudget.rs"]
pub mod NotifyBudget;

#[path = "Limits/SinkCapacity.rs"]
pub mod SinkCapacity;
