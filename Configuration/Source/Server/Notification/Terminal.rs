//! # Vine::Server::Notification::Actions::Terminal: terminal notification handlers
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

#[path = "Terminal/TerminalLifecycle.rs"]
pub mod TerminalLifecycle;

#[path = "Terminal/WindowCreateTerminal.rs"]
pub mod WindowCreateTerminal;
