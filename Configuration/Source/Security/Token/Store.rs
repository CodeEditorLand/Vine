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

use std::sync::OnceLock;

/// The process-wide cached session token.
pub(super) static Const:OnceLock<String> = OnceLock::new();
