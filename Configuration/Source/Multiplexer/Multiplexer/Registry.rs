//! # Vine::Multiplexer::Multiplexer::Registry: lookup and handler install
//!
//! ## Contract
//!
//! - Declares `InstallHandler`, `InstallRequestHandler` and `Lookup`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

pub mod InstallHandler;

pub mod InstallRequestHandler;

pub mod Lookup;
