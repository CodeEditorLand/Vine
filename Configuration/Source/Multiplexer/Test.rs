//! # Vine::Multiplexer::Test: multiplexer unit tests
//!
//! ## Contract
//!
//! - Exercises `Multiplexer::Core::Support::DecodeResponse::Fn`, `Delivery::IsSafeToFallback`,
//!   `DeregisterIf` and `AllocateIdentifier`.
//!
//! ## Limits
//!
//! - Unit tests only; no live stream.
//!
//! Schema index: this file declares the semantic category routers `Decode`,
//! `Delivery`, `Identifier` and `Registry`, plus `Support`, and holds no test
//! of its own.

mod Decode;

mod Delivery;

mod Identifier;

mod Registry;

mod Support;
