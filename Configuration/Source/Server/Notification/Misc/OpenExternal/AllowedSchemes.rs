//! # Vine::Server::Notification::Misc::OpenExternal::AllowedSchemes: accepted schemes
//!
//! ## Contract
//!
//! - `Const`: the schemes this atom will hand to the OS.
//!
//! ## Limits
//!
//! - A declaration only; `Policy::Fn` applies it.

/// The schemes this atom will hand to the OS.
pub const Const:&[&str] = &["http", "https", "mailto", "vscode"];
