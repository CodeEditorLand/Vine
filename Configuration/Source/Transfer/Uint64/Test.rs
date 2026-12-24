//! # Vine::Transfer::Uint64::Test: exact uint64 transfer tests
//!
//! ## Contract
//!
//! - Exercises `Parse::Fn`, `Format::Fn`, `ToJSON::Fn`, `FromJSON::Fn` and
//!   `MaxSafeInteger::Const`.
//!
//! ## Limits
//!
//! - Unit tests only.
//!
//! Schema index: this file declares the semantic category routers `Canonical`,
//! `JSON`, `Overflow` and `RoundTrip`, and holds no test of its own.

mod Canonical;

mod JSON;

mod Overflow;

mod RoundTrip;
