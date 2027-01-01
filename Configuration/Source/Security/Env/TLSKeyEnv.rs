//! # Vine::Security::Env::TLSKeyEnv: server private key path name
//!
//! ## Contract
//!
//! - `Const: &str = "MOUNTAIN_TLS_KEY"`: environment variable naming the PEM
//!   server private key path.
//!
//! ## Limits
//!
//! - A name only; `TLS::ServerTLSFromEnv::Fn` reads the file.

/// Environment variable naming the PEM server private key path.
pub const Const: &str = "MOUNTAIN_TLS_KEY";
