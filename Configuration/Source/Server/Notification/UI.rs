//! # Vine::Server::Notification::UI: UI notification handlers
//!
//! Router for the decoration, output, progress, status-bar and webview
//! children; each child owns its skip conditions.

#[path = "Decoration.rs"]
pub mod Decoration;

#[path = "Output.rs"]
pub mod Output;

#[path = "Progress.rs"]
pub mod Progress;

#[path = "StatusBar.rs"]
pub mod StatusBar;

#[path = "Webview.rs"]
pub mod Webview;
