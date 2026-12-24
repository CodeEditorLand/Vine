//! # Vine::Server::Notification::Command: command registry handlers
//!
//! ## Contract
//!
//! - Declares the command registry handlers: `RegisterCommand` and
//!   `UnregisterCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod RegisterCommand;

pub mod UnregisterCommand;
