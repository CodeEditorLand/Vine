//! # Vine::Server::Notification::UI::Webview: webview notification handlers
//!
//! ## Contract
//!
//! - Declares the webview handlers: `WebviewDispose`, `WebviewLifecycle` and
//!   `WebviewPostMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

#[path = "Webview/WebviewDispose.rs"]
pub mod WebviewDispose;

#[path = "Webview/WebviewLifecycle.rs"]
pub mod WebviewLifecycle;

#[path = "Webview/WebviewPostMessage.rs"]
pub mod WebviewPostMessage;
