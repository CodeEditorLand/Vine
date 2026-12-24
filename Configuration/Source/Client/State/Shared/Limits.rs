//! # Client::State::Shared::Limits: client retry, size and timeout limits
//!
//! ## Contract
//!
//! - Declares the shared client limits: `Attempt`, `Broadcast`, `Default`,
//!   `Interval` and `Message`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

pub mod Attempt;

pub mod Broadcast;

pub mod Default;

pub mod Interval;

pub mod Message;
