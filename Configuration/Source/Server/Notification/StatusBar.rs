//! # Vine::Server::Notification::UI::StatusBar: status bar notification handlers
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

#[path = "StatusBar/DisposeStatusBarItem.rs"]
pub mod DisposeStatusBarItem;

#[path = "StatusBar/SetStatusBarText.rs"]
pub mod SetStatusBarText;

#[path = "StatusBar/StatusBarLifecycle.rs"]
pub mod StatusBarLifecycle;

#[path = "StatusBar/StatusBarMessage.rs"]
pub mod StatusBarMessage;
