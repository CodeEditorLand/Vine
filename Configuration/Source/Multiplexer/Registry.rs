//! # Vine::Multiplexer::Registry: process-wide multiplexer registries
//!
//! ## Contract
//!
//! - Declares `Multiplexers` (one entry per sidecar identifier) and
//!   `RequestHandler` (the process-wide reverse-RPC handler).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one static.

#[path = "Registry/Multiplexers.rs"]
pub mod Multiplexers;

#[path = "Registry/RequestHandler.rs"]
pub mod RequestHandler;
