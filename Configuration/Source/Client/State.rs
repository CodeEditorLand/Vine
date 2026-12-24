//! # Client::State: shared client state
//!
//! ## Contract
//!
//! - Declares the shared client state module: `Shared`.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Shared;
