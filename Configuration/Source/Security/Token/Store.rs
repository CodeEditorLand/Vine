//! # Vine::Security::Token::Store: process-wide token cache
//!
//! ## Contract
//!
//! - `Const: OnceLock<String>`: caches the process-wide session token for the
//!   process lifetime.
//!
//! ## Limits
//!
//! - Process-local only; a child process receives the token through the
//!   environment.

/// The process-wide cached session token.
pub(super) static Const: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
