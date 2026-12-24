//! # Vine::Server::Notification::Terminal: terminal notification handlers
//!
//! ## Contract
//!
//! - Declares the terminal handlers: `TerminalLifecycle` and
//!   `WindowCreateTerminal`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod TerminalLifecycle;

pub mod WindowCreateTerminal;
