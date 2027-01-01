//! # Vine::Security::Env::AuthTokenMetadataKey: token metadata key
//!
//! ## Contract
//!
//! - `Const: &str = "x-vine-auth-token"`: gRPC metadata key carrying the
//!   per-session shared secret.
//!
//! ## Limits
//!
//! - A lowercase header name only; the value is never logged.

/// gRPC metadata key carrying the per-session shared secret.
pub const Const: &str = "x-vine-auth-token";
