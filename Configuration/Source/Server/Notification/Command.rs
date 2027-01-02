//! # Vine::Server::Notification::Actions::Command: command registry handlers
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

#[path = "Command/RegisterCommand.rs"]
pub mod RegisterCommand;

#[path = "Command/UnregisterCommand.rs"]
pub mod UnregisterCommand;
