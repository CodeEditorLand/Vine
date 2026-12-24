//! # Client::State::Shared::Retry: the connection retry budget
//!
//! ## Contract
//!
//! - Declares `Ceiling` and `Delay`, the backoff cap and base delay used by
//!   `ConnectToSideCar`.
//! - `MUST NOT` hold a definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Ceiling` and `Delay` own the
//!   values.

pub mod Ceiling;

pub mod Delay;
