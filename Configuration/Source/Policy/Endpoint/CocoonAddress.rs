//! # Vine::Policy::Endpoint::CocoonAddress: default Extension Host address
//!
//! ## Contract
//!
//! - `Const: &str = "[::1]:50052"`: default Extension Host bind address
//!   (loopback).
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Extension Host bind address (loopback).
pub const Const:&str = "[::1]:50052";
