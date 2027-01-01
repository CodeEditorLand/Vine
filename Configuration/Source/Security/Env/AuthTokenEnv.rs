//! # Vine::Security::Env::AuthTokenEnv: session-token environment name
//!
//! ## Contract
//!
//! - `Const: &str = "VINE_AUTH_TOKEN"`: environment variable carrying the
//!   per-session shared secret.
//!
//! ## Limits
//!
//! - A name only; the value is never logged.

/// Environment variable carrying the per-session shared secret.
pub const Const: &str = "VINE_AUTH_TOKEN";
