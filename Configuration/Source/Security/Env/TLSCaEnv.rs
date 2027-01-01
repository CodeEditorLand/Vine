//! # Vine::Security::Env::TLSCaEnv: optional client CA path name
//!
//! ## Contract
//!
//! - `Const: &str = "MOUNTAIN_TLS_CA"`: environment variable naming the
//!   optional PEM CA certificate path used by clients to verify the server
//!   certificate.
//!
//! ## Limits
//!
//! - A name only; `TLS::ClientTLSFromEnv::Fn` reads it when set.

/// Environment variable naming the optional PEM CA certificate path used by
/// clients to verify the server certificate.
pub const Const: &str = "MOUNTAIN_TLS_CA";
