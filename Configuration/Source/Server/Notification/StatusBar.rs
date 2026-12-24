//! # Vine::Server::Notification::StatusBar: status bar notification handlers
//!
//! ## Contract
//!
//! - Declares the status bar handlers: `DisposeStatusBarItem`,
//!   `SetStatusBarText`, `StatusBarLifecycle` and `StatusBarMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod DisposeStatusBarItem;

pub mod SetStatusBarText;

pub mod StatusBarLifecycle;

pub mod StatusBarMessage;
