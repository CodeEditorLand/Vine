//! # Vine::Policy::Endpoint::MountainAddress: default Mountain bind address
//!
//! ## Contract
//!
//! - `Const: &str = "[::1]:50051"`: default Mountain bind address (loopback).
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Mountain bind address (loopback).
pub const Const:&str = "[::1]:50051";
