//! # Vine::Server::Notification::Webview: webview notification handlers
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

pub mod WebviewDispose;

pub mod WebviewLifecycle;

pub mod WebviewPostMessage;
