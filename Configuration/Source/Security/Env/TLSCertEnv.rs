//! # Vine::Security::Env::TLSCertEnv: server certificate path name
//!
//! ## Contract
//!
//! - `Const: &str = "MOUNTAIN_TLS_CERT"`: environment variable naming the PEM
//!   server certificate path.
//!
//! ## Limits
//!
//! - A name only; `TLS::ServerTLSFromEnv::Fn` reads the file.

/// Environment variable naming the PEM server certificate path.
pub const Const: &str = "MOUNTAIN_TLS_CERT";
