//! # Vine::Multiplexer::Core: the multiplexer, its registry and stream helpers
//!
//! Router for the core multiplexer children; each child owns its contract.

#[path = "Codes.rs"]
pub mod Codes;

#[path = "Multiplexer.rs"]
pub mod Multiplexer;

#[path = "Registry.rs"]
pub mod Registry;

#[path = "RequestHandlerFn.rs"]
pub mod RequestHandlerFn;

#[path = "Support.rs"]
pub mod Support;
