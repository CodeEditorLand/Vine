//! # Vine::Security::Test: session auth and TLS helper tests
//!
//! ## Contract
//!
//! - Exercises token generation, comparison, metadata attachment, loopback
//!   assertion and the TLS environment configuration.
//!
//! ## Limits
//!
//! - Unit tests only; TLS env tests serialize on one mutex.
//!
//! Schema index: this file declares the semantic category routers `Loopback`,
//! `TLS` and `Token`, plus `Support`, and holds no test of its own.

mod Loopback;

mod Support;

mod TLS;

mod Token;
