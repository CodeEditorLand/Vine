//! # Vine::Security::Env::EnableTLSEnv: TLS switch environment name
//!
//! ## Contract
//!
//! - `Const: &str = "MOUNTAIN_ENABLE_TLS"`: environment variable enabling TLS
//!   on Vine servers and clients.
//!
//! ## Limits
//!
//! - A name only; `TLS::TLSEnabled::Fn` reads it.

/// Environment variable enabling TLS on Vine servers and clients.
pub const Const: &str = "MOUNTAIN_ENABLE_TLS";
