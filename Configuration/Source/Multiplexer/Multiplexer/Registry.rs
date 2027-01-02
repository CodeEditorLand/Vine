//! # Vine::Multiplexer::Core::Multiplexer::Registry: lookup and handler install
//!
//! ## Contract
//!
//! - Declares `InstallHandler`, `InstallRequestHandler` and `Lookup`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

#[path = "Registry/InstallHandler.rs"]
pub mod InstallHandler;

#[path = "Registry/InstallRequestHandler.rs"]
pub mod InstallRequestHandler;

#[path = "Registry/Lookup.rs"]
pub mod Lookup;
