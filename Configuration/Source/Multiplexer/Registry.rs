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

pub mod Multiplexers;

pub mod RequestHandler;
