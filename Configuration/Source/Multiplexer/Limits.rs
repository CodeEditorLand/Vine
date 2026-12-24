//! # Vine::Multiplexer::Limits: queue, pending and budget ceilings
//!
//! ## Contract
//!
//! - Declares `CancelBudget`, `MaxFrameBytes`, `MaxPending`, `MaxReverseTasks`,
//!   `NotifyBudget` and `SinkCapacity`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

pub mod CancelBudget;

pub mod MaxFrameBytes;

pub mod MaxPending;

pub mod MaxReverseTasks;

pub mod NotifyBudget;

pub mod SinkCapacity;
