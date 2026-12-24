//! # Vine::Security::TLS: optional TLS configuration from the environment
//!
//! ## Contract
//!
//! - Declares `TLSEnabled`, `ServerTLSFromEnv` and `ClientTLSFromEnv`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the TLS setup.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ClientTLSFromEnv;

pub mod ServerTLSFromEnv;

pub mod TLSEnabled;
