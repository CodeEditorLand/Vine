//! # Client::State::Shared::Retry::Delay: the first retry delay
//!
//! ## Contract
//!
//! - `Const: u64 = 200`: base delay in milliseconds; `ConnectToSideCar` doubles
//!   it per attempt up to `Ceiling::Const`.
//! - `MUST NOT` be zero: every retry waits at least this base before doubling.
//!
//! ## Limits
//!
//! - Does not bound the number of attempts; `Client::State::Shared::Limits::Attempt::Const` owns that.

/// First retry delay in milliseconds.
pub const Const: u64 = 200;

use std::time::Duration;
