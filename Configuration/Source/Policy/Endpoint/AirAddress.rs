//! # Vine::Policy::Endpoint::AirAddress: default Air bind address
//!
//! ## Contract
//!
//! - `Const: &str = "[::1]:50053"`: default Air bind address (loopback).
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Air bind address (loopback).
pub const Const:&str = "[::1]:50053";
